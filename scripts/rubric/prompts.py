#!/usr/bin/env python3
"""Find the director's own prompts that match a regex, across session transcripts — the check
behind "nothing after 2026-09-20 brought bands back" (Appendix A). Read-only; prints to stdout
and writes nothing, because the output is private prompt text.

    python3 -I scripts/rubric/prompts.py '<regex>' [--projects <root>] [--since YYYY-MM-DD]

A human prompt is a `user` record that is not meta, not a sidechain, not a compaction summary,
carries no tool result and does not open with a harness wrapper; prompts typed mid-turn are
`queue-operation` `enqueue` records and are included. The session running the script is skipped.
"""
import argparse
import os
import re
import sys

sys.dont_write_bytecode = True                  # no __pycache__ beside the scripts
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

NOT_HUMAN = ("<task-notification>", "<command-", "<local-command", "<system-reminder>",
             "This session is being continued", "Caveat:", "[Request interrupted")


def human_text(rec):
    t = rec.get("type")
    if t == "queue-operation" and rec.get("operation") == "enqueue":
        c = rec.get("content")
        return c.strip() if isinstance(c, str) else None
    if t != "user" or rec.get("isMeta") or rec.get("isCompactSummary") or rec.get("toolUseResult") is not None:
        return None
    c = (rec.get("message") or {}).get("content")
    if isinstance(c, list):
        if any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c):
            return None
        c = "\n".join(b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text")
    if not isinstance(c, str):
        return None
    c = c.strip()
    return None if not c or c.startswith(NOT_HUMAN) else c


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("regex")
    ap.add_argument("--projects", default=None)
    ap.add_argument("--since", default="")
    opts = ap.parse_args()
    pat = re.compile(opts.regex, re.I)
    seen, hits = set(), set()
    for path in C.transcripts(opts.projects):
        for rec in C.records(path, seen):
            text = human_text(rec)
            stamp = rec.get("timestamp") or ""
            if not text or stamp < opts.since:
                continue
            m = pat.search(text)
            if m:
                a, b = max(0, m.start() - 300), min(len(text), m.end() + 300)
                hits.add((stamp[:16], os.path.basename(os.path.dirname(path))[-30:], os.path.basename(path)[:8],
                          text[a:b].replace("\n", " ")))
    # a prompt typed mid-turn is logged twice, as a queue-operation and as a user record
    for stamp, proj, sid, snip in sorted(hits):
        print(f"{stamp}  {proj}  [{sid}]\n    {snip}\n")
    print(f"{len(hits)} prompts matched", file=sys.stderr)


if __name__ == "__main__":
    main()
