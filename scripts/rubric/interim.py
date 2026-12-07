#!/usr/bin/env python3
"""What an agent read between reading a task and starting it, when that broke the run. Read-only.

For every task spans.py started at its →doing because another task was read or filed after the
task's last read, classify each interim id by its link to the task — an edge of any kind, either
way, or a shared parent — through `portfolio q` over every registered store.

    python3 -I scripts/rubric/interim.py <spans.json>      # a spans.py output made WITHOUT --linked
"""
import json
import os
import sys
from collections import Counter

sys.dont_write_bytecode = True                  # no __pycache__ beside the scripts
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402


def main():
    d = json.load(open(sys.argv[1]))
    if d["stats"]["rule"]["linked"]:
        sys.exit("run this on a spans.py output made without --linked")
    _, kind_of = C.links()
    broken = [r for r in d["rows"] if r["kind"] == "started" and r.get("done") and r["start_by"] == "doing"
              and r["interim"]]
    runs, kinds, sizes = Counter(), Counter(), Counter()
    for r in broken:
        ks = [kind_of(r["id"], o) for o in r["interim"]]
        for k in ks:
            kinds[k or "unlinked"] += 1
        n = len(ks)
        sizes["1" if n == 1 else "2–3" if n <= 3 else "4+"] += 1
        linked = sum(1 for k in ks if k)
        runs["every interim task linked" if linked == n else "some linked" if linked else "none linked"] += 1
    print(f"runs broken by an interim read or filing: {len(broken)}")
    print("by link:", dict(runs))
    print("interim tasks per run:", dict(sizes))
    print("interim ids by link kind (an id per run):", dict(kinds.most_common()))


if __name__ == "__main__":
    main()
