#!/usr/bin/env python3
"""Share of sessions that use each verb, and each flag of the common verbs, at least once. Read-only.

    python3 -I scripts/survey/verbs.py      # needs $SURVEY_WORK/index.json and telemetry.json

The basis for what the skill's root teaches: a verb most sessions run belongs on the page every
session loads, and one few sessions run belongs in a reference. Counts the adopting repos' sessions
on the target release line that ran at least one verb; this checkout's own sessions are left out,
since they exercise the tool more than they use it. Prints counts only: no prompt text, no repo.
"""
import json
import os
import re
import sys
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

CALL = re.compile(r"meshwork['\"]?\s+(add|set|dep|ready|prime|lint|close|show)\b([^\n;&|]*)")
FLAG = re.compile(r"(?<![\w-])(--[a-z][a-z-]*)")


def main():
    tel = json.load(open(os.path.join(c.work(), "telemetry.json")))
    on = [s for s in tel if s["era"] == "on" and s["calls"]]
    n = len(on)
    print(f"sessions on the {c.meta()['era']} line that ran a verb: {n}")

    share = Counter(v for s in on for v in s["verbs"])
    print("\nverb: sessions using it at least once")
    for verb, k in share.most_common():
        print(f"  {verb:<18} {k:>4}  {100 * k / n:5.1f}%")

    # Flags are not in the telemetry: a second pass over the same transcripts' Bash calls. A verify
    # quoted on the command line brings its own flags with it (`--test`, `--manifest-path`).
    ids = {s["session"] for s in on}
    flags = Counter()
    for r in c.sessions():
        if r["session"] not in ids:
            continue
        seen = set()
        for line in open(r["path"], encoding="utf-8", errors="replace"):
            if '"Bash"' not in line or "meshwork" not in line:
                continue
            try:
                rec = json.loads(line)
            except ValueError:
                continue
            for b in (rec.get("message") or {}).get("content") or []:
                if not isinstance(b, dict) or b.get("name") != "Bash":
                    continue
                for m in CALL.finditer((b.get("input") or {}).get("command", "")):
                    verb, rest = m.group(1), m.group(2)
                    if verb == "dep":
                        seen.add(("dep", (rest.split() or ["?"])[0]))
                    seen.update((verb, f) for f in FLAG.findall(rest))
        flags.update(seen)
    print("\nflag: sessions using it at least once (three or more)")
    for (verb, flag), k in sorted(flags.items(), key=lambda kv: (kv[0][0], -kv[1])):
        if k >= 3:
            print(f"  {verb:<6} {flag:<16} {k:>4}  {100 * k / n:5.1f}%")


if __name__ == "__main__":
    main()
