#!/usr/bin/env python3
"""What pins cost to keep, read off the stores' own logs.

    python3 -I scripts/pins/repins.py

`cover` writes one log line per pin it writes: `- <stamp> cover <ref> @<sha12>`. The first line
for a (task, ref) is the pin being minted; every later one is a repin, and one whose hash equals
the line before it changed nothing. Also counts the commits that touched each store's pinned
documents. Read-only; prints counts only, stores as letters.
"""
import collections
import os
import re
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

LOG = re.compile(r"^- (\d{4}-\d\d-\d\d)T\d\d:\d\dZ cover (\S+) @([0-9a-f]{12})\s*$", re.M)


def main():
    head = ("store", "pinned tasks", "minted", "repins", "unchanged", "days", "busiest day", "most on one task",
            "documents", "commits to them")
    print(" | ".join(head))
    for repo, label in c.stores():
        minted = repins = unchanged = 0
        days, per_task, docs = collections.Counter(), [], set()
        for fm, body in c.documents(repo / "docs" / "meshwork"):
            hits = LOG.findall(body)
            if not hits:
                continue
            per_task.append(len(hits))
            last = {}
            for day, ref, sha in hits:
                if ref not in last:
                    minted += 1
                else:
                    repins += 1
                    unchanged += last[ref] == sha
                last[ref] = sha
                days[day] += 1
                base, path, _ = c.split_link(repo, ref.rsplit("#", 1)[0])
                if base == repo:
                    docs.add(path)
        if not per_task:
            continue
        log = subprocess.run(["git", "-C", str(repo), "log", "--format=%h", "--", *sorted(docs)],
                             capture_output=True, text=True)
        commits = len(log.stdout.split()) if log.returncode == 0 and docs else 0
        row = (label, len(per_task), minted, repins, unchanged, len(days), max(days.values()), max(per_task),
               len(docs), commits)
        print(" | ".join(str(x) for x in row))


if __name__ == "__main__":
    main()
