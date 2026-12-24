#!/usr/bin/env python3
"""The text one read of a program would print, and what it costs in bytes.

    python3 -I scripts/program/read.py <repo#id | label:<label>>...

Read-only over the portfolio union. The scope is rule 2 of `reach.py`: the roots, everything
under a member by `parent`, and every live task a member needs, in any store. Four tables:
the scope's size by store and status; its umbrellas (a member with children: children done
of all, the close date, and the stores its open needs sit in); its ready blockers (a ready
member with no live child that a live member waits on, most waiting first, with its place
among its own store's ready tasks and its claim); and its live asks by answer state.

The text printed here names no project: a store is a letter, a task its store's letter and a
number, and titles are left out. The byte count on the last line is of the same lines with
their real ids and each title cut to 56 bytes, which is what a verb would print.
"""
import collections
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

TOP = 10  # ready blockers listed


def main():
    union = c.Union()
    roots, seeded = c.seeds_from_argv(union)
    given = " ".join(sys.argv[1:])
    scope = union.reach(roots, needs="live")
    names = c.Names(union, scope)
    task = union.tasks
    done_at = {f["gid"]: f["day"] for f in c.q(
        "SELECT gid, substr(CAST(done_at AS VARCHAR), 1, 10) AS day FROM facts WHERE done_at IS NOT NULL")}
    lines = []  # (the line as printed here, the bytes a verb's line would carry)

    def say(masked, real=None):
        lines.append((masked, len((real or masked).encode()) + 1))

    def row(gid, text):
        """One task's line: masked here, and sized with its id and title."""
        say(f"  {names.task(gid)}  {text}", f"  {gid}  {text}  {task[gid]['title'][:56]}")

    stores = collections.Counter(task[g]["repo"] for g in scope)
    live = sum(1 for g in scope if union.live(g))
    say(f"program ({seeded}): {len(scope)} tasks in {len(stores)} stores, {live} live",
        f"program {given}: {len(scope)} tasks in {len(stores)} stores, {live} live")
    say("by store (open doing blocked · done dropped):")
    for repo, _ in stores.most_common():
        n = collections.Counter(task[g]["status"] for g in scope if task[g]["repo"] == repo)
        counts = f"{n['open']} {n['doing']} {n['blocked']} · {n['done']} {n['dropped']}"
        say(f"  {names.store(repo)}  {counts}", f"  {repo}  {counts}")

    umbrellas = sorted((g for g in scope if union.children[g]),
                        key=lambda g: (task[g]["status"] == "done", names.store(task[g]["repo"]), g))
    say(f"umbrellas ({len(umbrellas)}):")
    for gid in umbrellas:
        kids = union.children[gid]
        done = sum(1 for k in kids if k in task and task[k]["status"] == "done")
        text = f"{done}/{len(kids)}"
        if task[gid]["status"] == "done" and gid in done_at:
            text += f" · closed {done_at[gid]}"
        foreign = collections.Counter(
            task[n]["repo"] for k in kids | {gid} for n in union.needs[k]
            if union.live(n) and task[n]["repo"] != task[gid]["repo"])
        if foreign:
            masked = ", ".join(f"{names.store(r)} {n}" for r, n in foreign.most_common())
            real = ", ".join(f"{r} {n}" for r, n in foreign.most_common())
            say(f"  {names.task(gid)}  {text} · waits on {masked}",
                f"  {gid}  {text} · waits on {real}  {task[gid]['title'][:56]}")
        else:
            row(gid, text)

    queue = collections.defaultdict(list)
    for gid in union.graph:
        if gid in task and union.ready_leaf(gid):
            queue[task[gid]["repo"]].append(gid)
    for repo in queue:
        queue[repo].sort(key=lambda g: (task[g]["seq"] is None, task[g]["seq"] or 0, g))
    ready = [g for g in scope if union.ready_leaf(g)]
    blockers = sorted(((len(union.waiting(g) & scope), g) for g in ready), key=lambda b: (-b[0], b[1]))
    blockers = [b for b in blockers if b[0]]
    say(f"ready blockers ({len(blockers)} of {len(ready)} ready; waiting · place in its store's queue · claim):")
    for waiting, gid in blockers[:TOP]:
        mine = queue[task[gid]["repo"]]
        claim = "claimed" if task[gid]["claimed_by"] else "unclaimed"
        row(gid, f"{waiting} · {mine.index(gid) + 1}/{len(mine)} · {claim}")

    asks = [a for a in c.q("SELECT gid, status, answer_gid, answer_status FROM asks")
            if a["gid"] in scope and a["status"] in c.LIVE]
    state = collections.Counter(
        "answered" if a["answer_status"] == "done" else "being answered" if a["answer_gid"] else "unanswered"
        for a in asks)
    say(f"asks ({len(asks)} live): " + " · ".join(f"{k} {n}" for k, n in sorted(state.items())))

    for masked, _ in lines:
        print(masked)
    print(f"\n{len(lines)} lines; {sum(size for _, size in lines)} bytes with ids and titles")


main()
