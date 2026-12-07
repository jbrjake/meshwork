#!/usr/bin/env python3
"""Which sessions ran the pin verbs, and the shape of their `cover` calls.

    CLAUDE_PROJECTS=<transcript root> python3 -I scripts/pins/verbs.py     # default ~/.claude/projects

Reads the `command` of each Bash tool call and nothing else of a transcript, so a verb named in
skill text, a digest or a file never counts. A session is counted under the store whose checkout
it was started in. The session running this script is skipped. Read-only; prints counts only,
stores as letters, no prompt text and no command text.
"""
import collections
import json
import os
import re
import statistics
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

MW = r"(?:^|[\s/;&|(])meshwork['\"]?\s+(?:--json\s+)?"
VERBS = {
    "cover": re.compile(MW + r"cover\b"),
    "cover --repin": re.compile(MW + r"cover\b[^\n;&|]*--repin"),
    "spec audit": re.compile(MW + r"(?:portfolio\s+)?spec\s+audit\b"),
    "spec list": re.compile(MW + r"(?:portfolio\s+)?spec\s+list\b"),
    "q over covers": re.compile(MW + r"(?:portfolio\s+)?q\b[^\n]*\bcovers\b"),
}
COVER = re.compile(MW + r"cover\b([^\n;&|]*)")
LOOP = re.compile(r"\b(for|while|xargs)\b")
ME = {os.environ.get("CLAUDE_CODE_SESSION_ID"), os.environ.get("CLAUDE_CODE_BRIDGE_SESSION_ID")} - {None}


def commands(path):
    with path.open(errors="replace") as fh:
        for line in fh:
            if '"Bash"' not in line or "meshwork" not in line:
                continue
            try:
                content = (json.loads(line).get("message") or {}).get("content")
            except ValueError:
                continue
            for b in content if isinstance(content, list) else []:
                if isinstance(b, dict) and b.get("type") == "tool_use" and b.get("name") == "Bash":
                    cmd = (b.get("input") or {}).get("command") or ""
                    if "meshwork" in cmd:
                        yield cmd


def main():
    if not c.PROJECTS.is_dir():
        sys.exit(f"no transcripts at {c.PROJECTS} — set CLAUDE_PROJECTS")
    labels = c.stores()
    ran = collections.defaultdict(set)
    used = {v: collections.defaultdict(set) for v in VERBS}
    shape = collections.Counter()
    repin_cmds = looped = 0
    repins_in = collections.Counter()
    for f in c.PROJECTS.rglob("*.jsonl"):
        if f.stem in ME:
            continue
        label = c.project_label(labels, f.relative_to(c.PROJECTS).parts[0]) or "elsewhere"
        for cmd in commands(f):
            ran[label].add(f.stem)
            for verb, pat in VERBS.items():
                if pat.search(cmd):
                    used[verb][label].add(f.stem)
            calls = COVER.findall(cmd)
            for args in calls:
                kind = "repin" if "--repin" in args else "pin"
                target = "one ref" if "#sp-" in args else ("a shell variable" if "$" in args else "every pin of the task")
                shape[(kind, target)] += 1
                repins_in[f.stem] += kind == "repin"
            if any("--repin" in a for a in calls):
                repin_cmds += 1
                looped += bool(LOOP.search(cmd))

    print(f"sessions that ran a meshwork verb: {sum(len(s) for s in ran.values())}")
    for verb in VERBS:
        by = used[verb]
        print(f"\n{verb}: {sum(len(s) for s in by.values())} sessions")
        for label, s in sorted(by.items(), key=lambda kv: -len(kv[1])):
            print(f"  store {label:10} {len(s):>4} of {len(ran[label])} sessions")
    print("\ncover calls by shape")
    for (kind, target), n in sorted(shape.items(), key=lambda kv: -kv[1]):
        print(f"  {kind:6} {target:22} {n}")
    per = sorted(n for n in repins_in.values() if n)
    if per:
        print(f"\nrepin calls in a session that repinned: sessions {len(per)}, median {statistics.median(per)}, "
              f"most {per[-1]}")
    print(f"commands carrying a repin: {repin_cmds}, of which inside a for/while/xargs loop: {looped}")


if __name__ == "__main__":
    main()
