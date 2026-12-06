"""Read-only scan, second pass: every task in `doing` at a session's start, traced to the
session that ran `start` on it.

The digest's `- doing <id> …` line always carries the id (the claim after the title is
often clipped), so the claimant is taken from the record: the transcript that last ran
`meshwork start <id>` before this session began. From that transcript's own timestamps:
was it still writing, had it just ended, or was it long gone. Then what the new session
did with the task, and who closed it in the end.

Output is aggregate. No repo names, ids or titles are printed.
"""
import bisect
import collections
import datetime
import json
import pathlib
import re
import sys

# Usage: scan_doing.py <projects-dir>…  — each holds one directory per project, of *.jsonl
ROOTS = [pathlib.Path(a).expanduser() for a in sys.argv[1:]]
if not ROOTS:
    sys.exit("usage: scan_doing.py <transcript projects dir>…")
DOING = re.compile(r"^- doing (\S+) ")
FIRST_LINE = re.compile(r"^(\S+) — (?:\d+ open|no tasks|\d+ doing|\d+ blocked|\d+ done)")
IDTOK = re.compile(r"\b([a-z][a-z0-9]{1,3}-[0-9a-z]{4,8})\b")
SEG = re.compile(r"meshwork[\"']?\s+(start|close|reopen|drop|block|show|comment|verify|set)\b([^\n;&|]*)")
FOR = re.compile(r"for\s+(\w+)\s+in\s+([^;\n]+);\s*do")
WRITES = {"start", "close", "reopen", "drop", "block"}


def stamp(raw):
    i = raw.find('"timestamp":"')
    if i < 0:
        return None
    try:
        return datetime.datetime.fromisoformat(raw[i + 13:i + 37].replace("Z", "+00:00"))
    except ValueError:
        return None


def strings(node):
    if isinstance(node, str):
        yield node
    elif isinstance(node, dict):
        for v in node.values():
            yield from strings(v)
    elif isinstance(node, list):
        for v in node:
            yield from strings(v)


def commands(rec):
    msg = rec.get("message")
    if isinstance(msg, dict) and isinstance(msg.get("content"), list):
        for item in msg["content"]:
            if isinstance(item, dict) and item.get("type") == "tool_use":
                cmd = (item.get("input") or {}).get("command")
                if isinstance(cmd, str):
                    yield cmd


def events_of(cmd):
    loops = {var: IDTOK.findall(ids) for var, ids in FOR.findall(cmd)}
    for verb, rest in SEG.findall(cmd):
        ids = IDTOK.findall(rest)
        for var, listed in loops.items():
            if "$" + var in rest or "${" + var + "}" in rest:
                ids += listed
        for tid in ids:
            yield verb, tid


files = {}
for root in ROOTS:
    if root.is_dir():
        for p in root.glob("*/*.jsonl"):
            key = (p.parent.name, p.name)
            if key not in files or p.stat().st_size > files[key].stat().st_size:
                files[key] = p

minutes = {}                                     # key -> sorted minute stamps
digest = {}                                      # key -> (minute, doing ids)
events = collections.defaultdict(list)           # key -> [(minute, verb, id)]
by_task = collections.defaultdict(list)          # (project, id) -> [(minute, verb, key)]
for key, p in files.items():
    seen = set()
    with p.open(errors="replace") as fh:
        for raw in fh:
            t = stamp(raw)
            m = int(t.timestamp() // 60) if t else None
            if m is not None:
                seen.add(m)
            if key not in digest and "weather:" in raw:
                try:
                    rec = json.loads(raw)
                except ValueError:
                    rec = None
                if rec and rec.get("type") != "assistant":
                    for s in strings(rec):
                        if "\nweather:" not in s:
                            continue
                        lines = s.split("\n")
                        fm = next((x for x in map(FIRST_LINE.match, lines[:3]) if x), None)
                        if not fm:
                            continue
                        ids = [d.group(1) for d in map(DOING.match, lines) if d]
                        digest[key] = (m if m is not None else (min(seen) if seen else None), ids, fm.group(1))
                        break
            if '"tool_use"' in raw and "meshwork" in raw:
                try:
                    rec = json.loads(raw)
                except ValueError:
                    continue
                if m is None:
                    continue
                for cmd in commands(rec):
                    for verb, tid in events_of(cmd):
                        events[key].append((m, verb, tid))
                        if verb in WRITES:
                            by_task[tid].append((m, verb, key))
    minutes[key] = sorted(seen)
for v in by_task.values():
    v.sort()


def claimant_state(c, tm):
    ms = minutes.get(c, [])
    i = bisect.bisect_right(ms, tm)
    before = ms[i - 1] if i else None
    after = ms[i] if i < len(ms) else None
    if before is not None and after is not None and after - tm <= 30 and tm - before <= 30:
        return "1 still running (wrote within 30 min on both sides)"
    if after is not None:
        return "2a wrote again within 24h" if after - tm <= 24 * 60 else "2b wrote again, over 24h later"
    gap = (tm - before) / 60 if before is not None else None
    if gap is None:
        return "9 no timestamps"
    if gap < 1:
        return "3 ended under 1h before"
    if gap < 24:
        return "4 ended 1-24h before"
    if gap < 24 * 7:
        return "5 ended 1-7d before"
    return "6 ended over 7d before"


def age_bucket(hours):
    if hours < 1:
        return "under 1h"
    if hours < 24:
        return "1-24h"
    if hours < 72:
        return "1-3d"
    if hours < 168:
        return "3-7d"
    return "over 7d"


n_sessions = sum(1 for k in digest)
n_doing = sum(1 for k, (_, ids, _r) in digest.items() if ids)
rows = traced = untraced = own = other_dir = 0
tasks_traced = set()
tasks_old = set()
tasks_fresh = set()

# How often is another session on the same store active when a session starts?
by_repo = collections.defaultdict(list)
for k, (tm0, _ids, repo0) in digest.items():
    by_repo[repo0].append(k)


def active_around(k, tm0, span):
    ms = minutes.get(k, [])
    i = bisect.bisect_right(ms, tm0)
    return i > 0 and i < len(ms) and tm0 - ms[i - 1] <= span and ms[i] - tm0 <= span


overlap30 = overlap_any = 0
for k, (tm0, _ids, repo0) in digest.items():
    if tm0 is None:
        continue
    others = [o for o in by_repo[repo0] if o != k]
    if any(active_around(o, tm0, 30) for o in others):
        overlap30 += 1
    if any(minutes.get(o) and minutes[o][0] <= tm0 < minutes[o][-1] for o in others):
        overlap_any += 1
state = collections.Counter()
ages = collections.Counter()
outcome = collections.Counter()
cross = collections.Counter()
closer = collections.Counter()
closer_by_state = collections.Counter()
sessions_block = collections.Counter()     # key -> rows another session started
for key, (tm, ids, _repo) in digest.items():
    if tm is None:
        continue
    for tid in ids:
        rows += 1
        hist = by_task.get(tid, [])
        starts = [(m, k) for m, verb, k in hist if verb == "start" and m <= tm]
        if not starts:
            untraced += 1
            continue
        sm, c = starts[-1]
        if c == key:
            own += 1
            continue
        traced += 1
        if c[0] != key[0]:
            other_dir += 1
        sessions_block[key] += 1
        st = claimant_state(c, tm)
        state[st] += 1
        ages[age_bucket((tm - sm) / 60)] += 1
        tasks_traced.add(tid)
        (tasks_old if tm - sm >= 7 * 24 * 60 else tasks_fresh).add(tid)
        did = {verb for m, verb, t2 in events.get(key, []) if t2 == tid and m >= tm}
        if "close" in did:
            oc = "closed it"
        elif "reopen" in did:
            oc = "released it (reopen)"
        elif "drop" in did or "block" in did:
            oc = "dropped or blocked it"
        elif "start" in did:
            oc = "ran start on it"
        elif did:
            oc = "only read or commented on it"
        else:
            oc = "never named it"
        outcome[oc] += 1
        cross[(st, oc)] += 1
        closes = [(m, k) for m, verb, k in hist if verb == "close" and m > tm]
        if not closes:
            who = "nobody on record"
        elif closes[0][1] == c:
            who = "the session that started it"
        elif closes[0][1] == key:
            who = "the new session"
        else:
            who = "a third session"
        closer[who] += 1
        closer_by_state[(st, who)] += 1


def table(title, counter, total=None):
    total = total or sum(counter.values())
    print(title)
    for k, v in sorted(counter.items(), key=lambda kv: str(kv[0])):
        print(f"  {v:5d}  {100 * v / max(total, 1):3.0f}%  {k}")
    print()


print(f"transcripts scanned: {len(files)}")
print(f"sessions that opened with a meshwork digest: {n_sessions}")
print(f"  with at least one task in doing: {n_doing} ({100 * n_doing / max(n_sessions, 1):.0f}%)")
print(f"doing rows at session start: {rows}")
print(f"  another session of the same store was active within 30 min on both sides of the start: {overlap30}"
      f" ({100 * overlap30 / max(n_sessions, 1):.0f}%); any other session's span covered the start: {overlap_any}"
      f" ({100 * overlap_any / max(n_sessions, 1):.0f}%)")
print(f"  traced to another session's `start`: {traced} ({other_dir} of them started from a session rooted in another directory)")
print(f"  distinct tasks behind the traced rows: {len(tasks_traced)} — seen at an age over 7d: {len(tasks_old)}, seen younger: {len(tasks_fresh)}")
print(f"  no `start` on record before the session (human, script alias, or missing transcript): {untraced}")
print(f"  started earlier in the same transcript: {own}")
nb = len(sessions_block)
per = sorted(sessions_block.values())
print(f"sessions with at least one traced row: {nb} ({100 * nb / max(n_sessions, 1):.0f}% of digests)"
      f" — rows per such session: median {per[len(per) // 2] if per else 0}, max {per[-1] if per else 0}")
print()
table("the session that started it, at the moment the new session began", state)
table("age of the claim at that moment", ages)
table("what the new session did with it", outcome)
table("who closed it in the end", closer)
print("claimant state x what the new session did")
for (st, oc), v in sorted(cross.items()):
    print(f"  {v:5d}  {st}  ->  {oc}")
print()
print("claimant state x who closed it in the end")
for (st, who), v in sorted(closer_by_state.items()):
    print(f"  {v:5d}  {st}  ->  {who}")
