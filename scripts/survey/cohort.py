#!/usr/bin/env python3
"""The opener cohort on the target release: what the opening prompt says, what follows a wrap-up
prompt, filed against closed, where corrections are written. Reads $SURVEY_WORK/telemetry.json.

    python3 -I scripts/survey/cohort.py
"""
import json
import os
import re
import sys
from collections import Counter
from datetime import datetime

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402
import telemetry as tm  # noqa: E402

T = json.load(open(os.path.join(c.work(), "telemetry.json")))
NEW = c.NEW
G = [s for s in T if s["era"] in NEW and s["opener"]]
ALL = [s for s in T if s["era"] in NEW]
q = tm.q


def mins(a, b):
    try:
        return (datetime.fromisoformat(b.replace("Z", "+00:00")) - datetime.fromisoformat(a.replace("Z", "+00:00"))).total_seconds() / 60
    except Exception:
        return None


print(f"opener cohort, new era: {len(G)} sessions; all new-era sessions: {len(ALL)}")
# 1. the opener's own clauses
FOCUS = re.compile(r"\b(focus|prioriti[sz]e|this session|just work|only work|first\b)", re.I)
PAUSE = re.compile(r"\b(pause|natural break|fresh session|new session|wrap up)", re.I)
first = [s["prompts"][0]["text"] for s in G]
print(f"\n1. opener carries a focus/priority clause: {sum(1 for t in first if FOCUS.search(t))} ({tm.pct(sum(1 for t in first if FOCUS.search(t)), len(G))})")
print(f"   opener itself carries a pause/new-session clause: {sum(1 for t in first if PAUSE.search(t))}")
with_pause = [s for s in G if PAUSE.search(s["prompts"][0]["text"])]
wp = sum(1 for s in with_pause if any(tm.WRAP.search(p["text"]) for p in s["prompts"][1:]))
without = [s for s in G if not PAUSE.search(s["prompts"][0]["text"])]
wo = sum(1 for s in without if any(tm.WRAP.search(p["text"]) for p in s["prompts"][1:]))
print(f"   later wrap-up prompt needed anyway: with clause {wp}/{len(with_pause)}; without clause {wo}/{len(without)}")
print(f"   peak context with clause: median {q([s['ctx_max'] for s in with_pause if s['ctx_max']], .5):,}; without: {q([s['ctx_max'] for s in without if s['ctx_max']], .5):,}")

# 2. after the wrap-up prompt
rows = []
for s in G:
    ws = [p for p in s["prompts"][1:] if tm.WRAP.search(p["text"])]
    if not ws:
        continue
    w = ws[0]
    m = mins(w["ts"], s["end"])
    rows.append({"min": m, "tools": s["tools"] - w.get("tools", 0), "done": s["done"] - w["done"],
                 "handoffs": s["handoffs"] - w.get("handoffs", 0), "adds": s["adds"] - w.get("adds", 0),
                 "starts": s["verbs"].get("start", 0) - w["starts"], "ctx": w["ctx"], "ctx_end": s["ctx_max"],
                 "later_prompts": len(s["prompts"]) - w["turn"]})
print(f"\n2. after the first wrap-up prompt ({len(rows)} sessions):")
for k in ("min", "tools", "done", "handoffs", "adds", "starts", "later_prompts"):
    xs = [r[k] for r in rows if r[k] is not None]
    print(f"   {k:14s} median {q(xs, .5):.0f}  p75 {q(xs, .75):.0f}  p90 {q(xs, .9):.0f}  zero in {sum(1 for x in xs if x == 0)}")
print(f"   context growth after the prompt: median {q([r['ctx_end'] - r['ctx'] for r in rows if r['ctx']], .5):,} tokens")
print(f"   wrote a handoff after the prompt: {sum(1 for r in rows if r['handoffs'] > 0)}; filed a task after: {sum(1 for r in rows if r['adds'] > 0)}; closed a task after: {sum(1 for r in rows if r['done'] > 0)}")

# 3. sessions overall: handoff written at all, by cohort
print(f"\n3. sessions that wrote any handoff: {sum(1 for s in G if s['handoffs'])} of {len(G)}; any add: {sum(1 for s in G if s['adds'])}; any close: {sum(1 for s in G if s['done'])}")
print(f"   adds per session median {q([s['adds'] for s in G], .5)} p90 {q([s['adds'] for s in G], .9)}; closes median {q([s['done'] for s in G], .5)}; net (adds - closes) median {q([s['adds'] - s['done'] for s in G], .5)}, sessions adding more than they close: {sum(1 for s in G if s['adds'] > s['done'])}")
print(f"   totals: adds {sum(s['adds'] for s in G)}, closes {sum(s['done'] for s in G)}")

# 4. out-of-CLI reads and the doc excerpt
print(f"\n4. Read-tool opens of task files: {sum(s['read_store'] for s in ALL)} in {sum(1 for s in ALL if s['read_store'])} sessions; show --docs: {sum(s['show_docs'] for s in ALL)}")
print(f"   memory-file writes: {sum(s['mem_write'] for s in ALL)} in {sum(1 for s in ALL if s['mem_write'])} of {len(ALL)} sessions; new memory files written: {sum(len(s['mem_files']) for s in ALL)}")
# memory files written after a non-first prompt (i.e. as a correction's remedy) vs unprompted in turn 1
after = sum(1 for s in ALL for t in s["mem_files"] if t > 1)
print(f"   new memory files written after a follow-up prompt (turn > 1): {after}; in the opening turn: {sum(len(s['mem_files']) for s in ALL) - after}")
print(f"   harness todo tool: {sum(s['shadow'] for s in ALL)} calls in {sum(1 for s in ALL if s['shadow'])} sessions")

# 5. durations
d = [mins(s["start"], s["end"]) for s in G]
d = [x for x in d if x]
print(f"\n5. session wall time (min): median {q(d, .5):.0f} p75 {q(d, .75):.0f} p90 {q(d, .9):.0f}")
solo = [s for s in G if len(s["prompts"]) == 1]
print(f"   opener-alone sessions: {len(solo)}; closed >=1: {sum(1 for s in solo if s['done'])}; wrote a handoff: {sum(1 for s in solo if s['handoffs'])}; median closes {q([s['done'] for s in solo], .5)}; median tracker calls {q([s['calls'] for s in solo], .5)}; tracker share of tool calls median {q([s['calls'] / s['tools'] for s in solo if s['tools']], .5):.2f}")
by = Counter(); byn = Counter()
for s in G:
    byn[s["label"]] += 1
    by[s["label"]] += len(s["prompts"]) == 1
print("   opener-alone share by repo:", {k: f"{by[k]}/{byn[k]}" for k in sorted(byn, key=lambda k: -byn[k])})
