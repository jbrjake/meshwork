"""Shared by the scripts here: the portfolio union, read through this checkout's shim.

Every read is `portfolio q --json`, which writes nothing. A store prints as a letter, most
tasks in the scope first, and a task as its store's letter and a number.
"""
import collections
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SHIM = os.path.join(HERE, "..", "..", "docs", "meshwork", "meshwork")
LIVE = ("open", "doing", "blocked")


def q(sql):
    """The rows of one union query, each a dict by column."""
    run = subprocess.run([SHIM, "portfolio", "q", sql, "--json"], capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit(run.stderr.strip())
    data = json.loads(run.stdout)["data"]
    return [dict(zip(data["columns"], row)) for row in data["rows"]]


class Union:
    """Tasks, the graph view's rows, and the parent and needs edges, each way."""

    def __init__(self):
        self.tasks = {t["gid"]: t for t in q("SELECT gid, repo, status, seq, claimed_by, title FROM tasks")}
        self.graph = {g["gid"]: g for g in q("SELECT gid, unlock, ready, live_children FROM graph")}
        self.children = collections.defaultdict(set)
        self.parent = {}
        self.needs = collections.defaultdict(set)
        self.needed_by = collections.defaultdict(set)
        for e in q("SELECT src_gid, dst_gid, kind FROM edges WHERE kind IN ('parent', 'needs')"):
            src, dst = e["src_gid"], e["dst_gid"]
            if e["kind"] == "parent":
                self.children[dst].add(src)
                self.parent[src] = dst
            else:
                self.needs[src].add(dst)
                self.needed_by[dst].add(src)

    def live(self, gid):
        return gid in self.tasks and self.tasks[gid]["status"] in LIVE

    def ready_leaf(self, gid):
        row = self.graph.get(gid)
        return bool(row and row["ready"] and not row["live_children"])

    def waiting(self, gid):
        """The live tasks that need this one, through any number of needs."""
        seen, stack = set(), [gid]
        while stack:
            for dependent in self.needed_by[stack.pop()]:
                if dependent not in seen and self.live(dependent):
                    seen.add(dependent)
                    stack.append(dependent)
        return seen

    def reach(self, roots, needs="live", parents=False, siblings=False):
        """A scope from `roots`. Always: everything under a member by `parent`.
        needs: None, "live" or "any", the needs of a member that are followed.
        parents: take in the parent chain of what a need reached.
        siblings: and everything under those parents."""
        members, above = set(roots), set()
        grew = True
        while grew:
            grew = False
            for gid in list(members):
                reached = set()
                if needs:
                    reached = {n for n in self.needs[gid] if needs == "any" or self.live(n)}
                if parents:
                    for n in reached:
                        up = self.parent.get(n)
                        while up and up not in above:
                            above.add(up)
                            grew = True
                            up = self.parent.get(up)
                new = self.children[gid] | reached
                if not new <= members:
                    members |= new
                    grew = True
            if siblings and not above <= members:
                members |= above
                grew = True
        return {gid for gid in members | above if gid in self.tasks}


class Names:
    """Letters for stores and numbers for tasks, in the order a scope gives them."""

    def __init__(self, union, scope):
        count = collections.Counter(union.tasks[g]["repo"] for g in scope)
        self.letter = {repo: chr(ord("A") + i) for i, (repo, _) in enumerate(count.most_common())}
        self.union = union
        self.numbers = {}

    def store(self, repo):
        return self.letter.setdefault(repo, chr(ord("A") + len(self.letter)))

    def task(self, gid):
        number = self.numbers.setdefault(gid, len(self.numbers) + 1)
        return f"{self.store(self.union.tasks[gid]['repo'])}#{number}"


def seeds_from_argv(union):
    """The program's seeds: each argument a root task, `repo#id`, or `label:<l>` for every
    task of any store that carries the label. Returns (the seeds, how many of each kind)."""
    if not sys.argv[1:]:
        sys.exit("usage: give the program's seeds, each as repo#id or label:<label>")
    roots = [a for a in sys.argv[1:] if not a.startswith("label:")]
    labels = {a.split(":", 1)[1] for a in sys.argv[1:] if a.startswith("label:")}
    for gid in roots:
        if gid not in union.tasks:
            sys.exit(f"no task {gid} in the union")
    labelled = set()
    if labels:
        labelled = {row["gid"] for row in q("SELECT gid, label FROM labels")
                    if row["label"] in labels and row["gid"] in union.tasks}
    return set(roots) | labelled, f"{len(roots)} root(s), {len(labels)} label(s) on {len(labelled)} tasks"
