#!/usr/bin/env python3
"""Time to completion per task, from Claude Code session transcripts. Read-only.

The span is the director's (2026-12-02; docs/pending/SPIKE-prioritization-rubric.md Appendix A.1): from the
agent reading the task to its close, not from `start`. "find when they move to doing, then go
back to when they read/show, and if they didn't read any other tasks in the interim, start with
the read, not the doing." A task the session filed counts from its filing (the director, same day).

    python3 -I scripts/rubric/spans.py <out.json>                 # the director's rule
    python3 -I scripts/rubric/spans.py <out.json> --prime         # + the SessionStart digest reads
    python3 -I scripts/rubric/spans.py <out.json> --linked        # reads of linked tasks don't break a run
    python3 -I scripts/rubric/spans.py <out.json> --stop-at-transitions   # nor does it cross another task's start/close
    python3 -I scripts/rubric/spans.py <out.json> --clip-at-transitions   # a crossing span starts after the last one

Events, per session (main chain; a record counted once across files, by uuid):
  read  {ids}  a tool result's `show` headers (`<id> — <title> [<status>]`), or a Read tool call,
               or a cat/sed/head/tail/less/bat command, on docs/meshwork/[archive/]<id>-*.md
  filed {ids}  an `add` result naming the ids it minted — one event for a batch
  prime {ids}  a SessionStart digest (or a `prime` result) naming ids on `next →` lines
  doing id / done id   transition lines in tool results (`<id> open→doing`, `<id> doing→done`)

The rule: from the task's first →doing in the session, walk back. A read or filing that names
the task moves the span's start to it and the walk goes on; one that names only other tasks ends
the walk. A `prime` event counts only with --prime. Other tasks' transitions do not end the walk
unless --stop-at-transitions; a span that crosses one is flagged `other_transition`, and with
--clip-at-transitions it starts at the last such transition instead. No event
reached: the span starts at the →doing. It ends at the task's first →done after its →doing in
the same session. A task that reaches →done with no →doing in the session is walked back from
its →done instead (kind `never_started`).

Per row: the span's start and what started it, wall-clock hours (span, before →doing, in
`doing`), fresh tokens inside the span (input + cache creation + output, each assistant
message once), and for a task whose run was broken, the other ids read between its last read
and its →doing (`interim`), which interim.py classifies.
"""
import argparse
import json
import os
import re
import sys

sys.dont_write_bytecode = True                  # no __pycache__ beside the scripts
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as C  # noqa: E402

SHOW_HEAD = re.compile(r"(?m)^(%s) — .+ \[(?:open|doing|blocked|done|dropped)\]\s*$" % C.ID)
TRANS = re.compile(r"(?m)\b(%s) (?:open|doing|blocked|done|dropped)→(doing|done)\b" % C.ID)
FILE_READ_CMD = re.compile(r"\b(?:cat|sed|head|tail|less|bat)\b[^|;&]*docs/meshwork/(?:archive/)?(%s)-" % C.ID)
FILE_PATH = re.compile(r"docs/meshwork/(?:archive/)?(%s)-[^/]*\.md$" % C.ID)
ADDED = re.compile(r"(?m)^(%s)\s*\n\s+docs/meshwork/" % C.ID)
NEXT = re.compile(r"next → (?:\S+#)?(%s)\b" % C.ID)
SETS = ("read", "filed", "prime")


def session_events(path, seen):
    """(events sorted by stamp, [(stamp, fresh tokens)]) for one transcript."""
    events, usage, seen_msg = [], [], set()
    for rec in C.records(path, seen):
        t = C.ts(rec.get("timestamp"))
        if t is None:
            continue
        att = rec.get("attachment")
        if rec.get("type") == "attachment" and isinstance(att, dict):
            if att.get("hookEvent") == "SessionStart":
                named = frozenset(NEXT.findall(str(att.get("content") or "")))
                if named:
                    events.append((t, "prime", named))
            continue
        msg = rec.get("message") or {}
        if rec.get("type") == "assistant":
            mid, us = msg.get("id"), msg.get("usage") or {}
            if mid and us and mid not in seen_msg:
                seen_msg.add(mid)
                usage.append((t, (us.get("input_tokens") or 0) + (us.get("cache_creation_input_tokens") or 0)
                              + (us.get("output_tokens") or 0)))
        content = msg.get("content")
        if not isinstance(content, list):
            continue
        for b in content:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use":
                inp = b.get("input") or {}
                ids = set()
                if b.get("name") == "Read":
                    m = FILE_PATH.search(inp.get("file_path") or "")
                    ids |= {m.group(1)} if m else set()
                elif b.get("name") == "Bash":
                    ids |= set(FILE_READ_CMD.findall(inp.get("command") or ""))
                if ids:
                    events.append((t, "read", frozenset(ids)))
            elif b.get("type") == "tool_result":
                out = C.text_of(b.get("content"))
                shown = frozenset(SHOW_HEAD.findall(out))
                if shown:
                    events.append((t, "read", shown))
                filed = frozenset(ADDED.findall(out))
                if filed:
                    events.append((t, "filed", filed))
                named = frozenset(NEXT.findall(out))
                if named and "meshwork —" in out:
                    events.append((t, "prime", named))
                for m in TRANS.finditer(out):
                    events.append((t, m.group(2), m.group(1)))
    events.sort(key=lambda e: e[0])
    return events, usage


def walk_back(events, k, tid, prime=False, linked=None, stop_transitions=False):
    """Index of the earliest read/filing of tid reached walking back from events[k], or None."""
    start = None
    for j in range(k - 1, -1, -1):
        _, kind, p = events[j]
        if kind not in SETS:
            if stop_transitions and p != tid:
                break
            continue
        if kind == "prime" and not prime:
            continue
        if tid in p:
            start = j
            continue
        if linked is not None and all(linked(tid, o) for o in p):
            continue
        break
    return start


def interim(events, k, tid, prime=False):
    """Other ids read or filed between the task's last read/filing and events[k]."""
    last = max((j for j in range(k) if events[j][1] in SETS and (events[j][1] != "prime" or prime)
                and tid in events[j][2]), default=None)
    if last is None:
        return None
    return sorted({o for _, kind, p in events[last + 1:k] if kind in SETS and (kind != "prime" or prime)
                   for o in p if o != tid})


def tokens_between(usage, a, b):
    return sum(f for t, f in usage if a <= t <= b)


def clip(events, start, k, tid):
    """The last other task's transition in events[start:k], or None."""
    return max((j for j in range(start, k) if events[j][1] in ("doing", "done") and events[j][2] != tid),
               default=None)


def row_for(events, usage, k, tid, kind, opts, linked, sid):
    t = events[k][0]
    start = walk_back(events, k, tid, opts.prime, linked, opts.stop_at_transitions)
    crossed = clip(events, start, k, tid) if start is not None else None
    row = {"session": sid, "id": tid, "kind": kind,
           "start_by": events[start][1] if start is not None else ("doing" if kind == "started" else None),
           "batch_start": start is not None and len(events[start][2]) > 1,
           "other_transition": crossed is not None,
           "interim": interim(events, k, tid, opts.prime) if start is None else None}
    if opts.clip_at_transitions and crossed is not None:
        start, row["start_by"] = crossed, "after another task's transition"
    row["start"] = events[start][0].isoformat() if start is not None else None
    if kind == "started":
        close = next((j for j in range(k + 1, len(events)) if events[j][1] == "done" and events[j][2] == tid), None)
        row["doing"] = t.isoformat()
        row["done"] = events[close][0].isoformat() if close is not None else None
        if close is not None:
            a, b = (events[start][0] if start is not None else t), events[close][0]
            row.update(span_h=(b - a).total_seconds() / 3600, before_doing_h=(t - a).total_seconds() / 3600,
                       doing_h=(b - t).total_seconds() / 3600, tokens=tokens_between(usage, a, b),
                       tokens_before_doing=tokens_between(usage, a, t))
    else:
        row["done"] = t.isoformat()
        if start is not None:
            a = events[start][0]
            row.update(span_h=(t - a).total_seconds() / 3600, tokens=tokens_between(usage, a, t))
    return row


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("out")
    ap.add_argument("--prime", action="store_true", help="a SessionStart digest naming the task is a read")
    ap.add_argument("--linked", action="store_true", help="reads of linked tasks do not break a run")
    ap.add_argument("--stop-at-transitions", action="store_true",
                    help="another task's start or close ends the walk back")
    ap.add_argument("--clip-at-transitions", action="store_true",
                    help="a span that crosses another task's start or close starts at the last such one")
    ap.add_argument("--projects", default=None, help="transcript root (default: CLAUDE_PROJECTS or ~/.claude/projects)")
    opts = ap.parse_args()
    out = C.out_path(opts.out)
    linked = C.links()[0] if opts.linked else None
    seen, rows = set(), []
    stats = {"sessions": 0, "sessions_with_a_transition": 0,
             "rule": {"prime": opts.prime, "linked": opts.linked, "stop_at_transitions": opts.stop_at_transitions,
                      "clip_at_transitions": opts.clip_at_transitions},
             "projects": opts.projects or C.PROJECTS}
    for path in C.transcripts(opts.projects):
        events, usage = session_events(path, seen)
        stats["sessions"] += 1
        if not any(e[1] in ("doing", "done") for e in events):
            continue
        stats["sessions_with_a_transition"] += 1
        sid = os.path.basename(path)[:8]
        handled = set()
        for k, (t, kind, tid) in enumerate(events):
            if kind == "doing" and tid not in handled:
                handled.add(tid)
                rows.append(row_for(events, usage, k, tid, "started", opts, linked, sid))
        started = {e[2] for e in events if e[1] == "doing"}
        for k, (t, kind, tid) in enumerate(events):
            if kind == "done" and tid not in started and tid not in handled:
                handled.add(tid)
                rows.append(row_for(events, usage, k, tid, "never_started", opts, linked, sid))
    json.dump({"stats": stats, "rows": rows}, open(out, "w"))
    print(json.dumps(stats), f"{len(rows)} rows -> {out}")


if __name__ == "__main__":
    main()
