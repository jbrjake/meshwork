#!/usr/bin/env python3
"""Windowed, anonymized reader for one indexed session transcript. Read-only.

    python3 -I scripts/survey/read.py <session-id-prefix>               # context around each keyword prompt
    python3 -I scripts/survey/read.py <session-id-prefix> --turn 7      # one prompt's window (--before/--after)
    python3 -I scripts/survey/read.py <session-id-prefix> --mw          # every tracker event, in order
    python3 -I scripts/survey/read.py <session-id-prefix> --sql         # each `meshwork q` call and what surrounds it
    python3 -I scripts/survey/read.py <session-id-prefix> --prompts     # only the human prompts
    python3 -I scripts/survey/read.py <session-id-prefix> --every       # context around every later prompt
    python3 -I scripts/survey/read.py <session-id-prefix> --hints       # context around each line the tracker
                                                                        # prints at a transition (common.HINTS)
    python3 -I scripts/survey/read.py <session-id-prefix> --grep <rx>   # context around tracker events matching <rx>

A window is the last --before events ahead of a human prompt, the prompt, and the first --after
events after it. An event is an assistant text, a tracker-relevant tool call, or that call's
result; tool calls that do not touch the tracker fold into a count. Sibling repo names, their task
ids and the director's name are replaced with neutral labels on the way out (repo-A, A-1a2b3c4);
`meshwork` and its own ids stay. Needs $SURVEY_WORK/index.json (scripts/survey/index.py).
"""
import argparse
import json
import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

MW_RX = re.compile(r"meshwork|docs/meshwork/|\.meshwork-version|\b[a-z]{2}-(?=[a-z0-9]*\d)[a-z0-9]{7}\b", re.I)
MEM_RX = re.compile(r"/memory/[\w.-]+\.md|MEMORY\.md|TODO\.md|HANDOFF\.md", re.I)
SHADOW_TOOLS = {"TaskCreate", "TaskUpdate", "TodoWrite", "TaskList"}


def load(path, a):
    """-> events: dicts {k: user|text|call|result|other, turn, ts, s, sql?}"""
    ev, tools, queued, turn = [], {}, set(), 0
    for line in open(path, encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        typ, ts = rec.get("type"), (rec.get("timestamp") or "")[5:16].replace("T", " ")
        if typ == "queue-operation" and rec.get("operation") == "enqueue":
            t = (rec.get("content") or "").strip()
            if t and t not in queued and not t.startswith(c.WRAPPERS):
                queued.add(t)
                turn += 1
                ev.append({"k": "user", "turn": turn, "ts": ts, "s": t, "q": True})
            continue
        if typ not in ("user", "assistant"):
            continue
        side = bool(rec.get("isSidechain"))
        content = (rec.get("message") or {}).get("content")
        if typ == "user":
            if isinstance(content, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in content):
                for b in content:
                    if isinstance(b, dict) and b.get("type") == "tool_result" and tools.get(b.get("tool_use_id")):
                        flag = "ERROR " if b.get("is_error") else ""
                        ev.append({"k": "result", "turn": turn, "ts": ts,
                                   "s": flag + c.clip(c.text_of(b.get("content")), a.max_result)})
                continue
            if rec.get("isMeta") or side:
                continue
            t = c.SYSREM.sub("", c.text_of(content)).strip()
            if not t or t.startswith(c.WRAPPERS) or t in queued:
                continue
            turn += 1
            ev.append({"k": "user", "turn": turn, "ts": ts, "s": t, "q": False})
            continue
        for b in content or []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "text" and b.get("text", "").strip() and not side:
                ev.append({"k": "text", "turn": turn, "ts": ts, "s": c.clip(b["text"], a.max_text)})
            elif b.get("type") == "tool_use":
                name, inp = b.get("name", ""), b.get("input") or {}
                if name == "Bash":
                    label = inp.get("command", "")
                elif name in ("Edit", "Write", "MultiEdit", "Read"):
                    label = inp.get("file_path", "")
                    flat = lambda s, n: c.clip(s, n).replace("\n", " ⏎ ")
                    if name == "Edit":
                        label += f"  old=«{flat(inp.get('old_string', ''), 100)}» new=«{flat(inp.get('new_string', ''), 140)}»"
                    elif name == "Write":
                        label += f"  content=«{flat(inp.get('content', ''), 240)}»"
                elif name == "Skill":
                    label = (inp.get("skill") or "") + " " + (inp.get("args") or "")
                else:
                    label = c.clip(json.dumps(inp), 200)
                rel = (bool(MW_RX.search(label)) or name == "Skill" or name in SHADOW_TOOLS
                       or (name in ("Edit", "Write") and MEM_RX.search(label)))
                tools[b.get("id")] = rel
                if rel:
                    e = {"k": "call", "turn": turn, "ts": ts,
                         "s": f"{name}{' [sub]' if side else ''}: {c.clip(label, a.max_cmd)}"}
                    if name == "Bash" and c.MW_Q.search(label):
                        e["sql"] = 1 + sum(1 for _, rx in c.SQL_FEATURES if rx.search(label))
                    ev.append(e)
                elif not side:
                    ev.append({"k": "other", "turn": turn, "ts": ts, "s": name})
    return ev


def emit(ev, lo, hi, mark=None):
    """Print events[lo:hi], folding runs of non-tracker tool calls."""
    run = 0
    for i in range(max(lo, 0), min(hi, len(ev))):
        e = ev[i]
        if e["k"] == "other":
            run += 1
            continue
        if run:
            print(f"      (… {run} non-tracker tool calls)")
            run = 0
        if e["k"] == "user":
            star = "★ " if mark is not None and i in mark else ""
            kws = sorted({m.group(1).lower() for m in c.KEYWORDS.finditer(e["s"])})
            print(f"\n=== {star}DIRECTOR turn {e['turn']} @{e['ts']}{' (typed mid-turn)' if e['q'] else ''} {kws if kws else ''}\n{c.scrub(c.clip(e['s'], 2500))}\n")
        elif e["k"] == "text":
            print(f"  [agent @{e['ts'][6:]}] {c.scrub(e['s'])}")
        elif e["k"] == "call":
            print(f"    → {c.scrub(e['s'])}")
        else:
            star = "★ " if mark is not None and i in mark else ""
            print(f"    ← {star}{c.scrub(e['s'])}")
    if run:
        print(f"      (… {run} non-tracker tool calls)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("session")
    ap.add_argument("--turn", type=int)
    ap.add_argument("--before", type=int, default=14)
    ap.add_argument("--after", type=int, default=18)
    ap.add_argument("--mw", action="store_true")
    ap.add_argument("--sql", action="store_true")
    ap.add_argument("--prompts", action="store_true")
    ap.add_argument("--every", action="store_true")
    ap.add_argument("--hints", action="store_true")
    ap.add_argument("--grep")
    ap.add_argument("--sql-min", type=int, default=2)
    ap.add_argument("--max-text", type=int, default=650)
    ap.add_argument("--max-result", type=int, default=450)
    ap.add_argument("--max-cmd", type=int, default=420)
    a = ap.parse_args()
    if a.sql:
        a.max_cmd, a.max_result, a.max_text = 1300, 500, 350
    rows = [r for r in c.sessions() if r["session"].startswith(a.session)]
    if len(rows) != 1:
        sys.exit(f"{len(rows)} sessions match {a.session!r}")
    r = rows[0]
    ev = load(r["path"], a)
    users = [i for i, e in enumerate(ev) if e["k"] == "user"]
    n_call = sum(1 for e in ev if e["k"] == "call")
    print(f"# session {r['session'][:8]}  repo={r['label']}  start={r['start'][:16]}Z  era={r['era']} ({c.meta()['era']})  "
          f"prompts={len(users)}  tracker-calls={n_call}  size={r['bytes'] // 1024}K")
    if a.prompts:
        for i in users:
            emit(ev, i, i + 1)
        return
    if a.mw:
        emit([e for e in ev if e["k"] != "other"], 0, 10 ** 9)
        return
    if a.sql:
        every = [i for i, e in enumerate(ev) if e.get("sql")]
        qs = [i for i in every if ev[i]["sql"] - 1 >= a.sql_min]
        print(f"# {len(every)} q calls in the session; showing the {len(qs)} with >= {a.sql_min} SQL features (join, group by, subquery, exists, aggregate, …)")
        for i in qs:
            lo = i
            while lo > 0 and ev[lo - 1]["k"] not in ("text", "user"):
                lo -= 1
            hi = i + 1
            while hi < len(ev) and ev[hi]["k"] not in ("text", "user"):
                hi += 1
            print(f"\n----- q call (turn {ev[i]['turn']})")
            emit(ev, max(lo - 1, 0), min(hi + 1, len(ev)))
        return
    rx = c.HINT_RX if a.hints else re.compile(a.grep, re.I) if a.grep else None
    if a.turn:
        targets = [i for i in users if ev[i]["turn"] == a.turn]
    elif rx:
        targets = [i for i, e in enumerate(ev) if e["k"] in ("call", "result") and rx.search(e["s"])]
        print(f"# {len(targets)} tracker events match")
    else:
        targets = [i for i in users[1:] if a.every or c.KEYWORDS.search(ev[i]["s"])]
        print("\n##### SESSION START")
        emit(ev, 0, min(users[0] + 12, len(ev)) if users else 12)
    spans = []
    for i in targets:
        lo, hi = i - a.before, i + 1 + a.after
        if spans and lo <= spans[-1][1]:
            spans[-1][1] = hi
        else:
            spans.append([lo, hi])
    mark = set(targets)
    for lo, hi in spans:
        print(f"\n##### WINDOW (events {max(lo, 0)}–{min(hi, len(ev))} of {len(ev)})")
        emit(ev, lo, hi, mark)
    if not a.turn and not rx and users:
        print("\n##### SESSION END (last events)")
        emit(ev, len(ev) - 6, len(ev))


if __name__ == "__main__":
    main()
