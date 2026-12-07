#!/usr/bin/env python3
"""For tasks spans.py started at their →doing with nothing to walk back to — no read or filing
of the task before it in the session — what else named the task before the `start`. Read-only.

    python3 -I scripts/rubric/why_unread.py <spans.json>

Classes: named before the `start` by another tool call (by tool, and by the meshwork verb
nearest before the id in a Bash command), or by nothing at all.
"""
import json
import os
import re
import sys
from collections import Counter, defaultdict

sys.dont_write_bytecode = True                  # no __pycache__ beside the scripts
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

VERB = re.compile(r"meshwork\S*\s+(?:--?\S+\s+)*([a-z]+)")


def mentions(path):
    """(stamp, id, label) for every tool call naming an id; label is the tool, or for Bash the
    meshwork verb nearest before the id (`shell` when there is none)."""
    out = []
    for rec in C.records(path, set()):
        t = C.ts(rec.get("timestamp"))
        content = (rec.get("message") or {}).get("content")
        if t is None or not isinstance(content, list):
            continue
        for b in content:
            if not isinstance(b, dict) or b.get("type") != "tool_use":
                continue
            inp = b.get("input") or {}
            if b.get("name") == "Bash":
                cmd = inp.get("command") or ""
                for m in set(re.findall(C.ID, cmd)):
                    verbs = VERB.findall(cmd[:cmd.find(m)])
                    out.append((t, m, verbs[-1] if verbs else "shell"))
            else:
                for m in set(re.findall(C.ID, json.dumps(inp, ensure_ascii=False))):
                    out.append((t, m, b.get("name")))
    return out


def main():
    d = json.load(open(sys.argv[1]))
    root = d["stats"].get("projects")
    want = defaultdict(list)
    for r in d["rows"]:
        if r["kind"] == "started" and r.get("done") and r["start_by"] == "doing" and not r["interim"]:
            want[r["session"]].append(r)
    cls, labels = Counter(), Counter()
    for path in C.transcripts(root):
        sid = os.path.basename(path)[:8]
        if sid not in want:
            continue
        ms = mentions(path)
        for r in want[sid]:
            t = C.ts(r["doing"])
            prior = {lab for (s, i, lab) in ms if i == r["id"] and s < t and lab != "start"}
            if prior:
                cls["named before the start by another call"] += 1
                labels.update(prior)
            else:
                cls["nothing before the start names it"] += 1
    print(f"started at →doing with nothing to walk back to: {sum(len(v) for v in want.values())}")
    for k, v in cls.most_common():
        print(f"  {v:4d}  {k}")
    print("  calls that named it (a task counted once per label):", dict(labels.most_common(10)))


if __name__ == "__main__":
    main()
