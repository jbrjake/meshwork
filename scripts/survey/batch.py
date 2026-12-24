#!/usr/bin/env python3
"""Selection views of the index, and the analysts' batches.

    python3 -I scripts/survey/batch.py counts                 # the selection funnel, by era and repo label
    python3 -I scripts/survey/batch.py rank [N] [on|before]   # candidates, most keyword-heavy first
    python3 -I scripts/survey/batch.py census [clip]          # every keyword-hit prompt on the target release, scrubbed
    python3 -I scripts/survey/batch.py batches <n_friction> <n_sql> [every]   # -> $SURVEY_WORK/batches/*.txt (needs telemetry.json)

`every` widens the friction selection from opener sessions with a keyword-bearing later prompt to
every session on the target release in which the director typed again.
"""
import json
import os
import sys
from collections import Counter, defaultdict

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common  # noqa: E402

rows = common.sessions()
for r in rows:
    r["strong"] = sum(1 for h in r["hits"] if {"why", "um", "umm", "ummmm", "meshwork"} & set(h["kw"]))
NEW = set(common.NEW)
mode = sys.argv[1]

if mode == "counts":
    op = [r for r in rows if r["opener"]]
    sel = [r for r in op if r["hits"]]
    print("all sessions:", len(rows), " opener:", len(op), " opener+hits:", len(sel))
    print("era of opener sessions:   ", dict(Counter(r["era"] for r in op)))
    print("era of selected sessions: ", dict(Counter(r["era"] for r in sel)))
    by = defaultdict(lambda: [0, 0, 0, 0])
    for r in op:
        b = by[r["label"]]
        b[0] += 1
        b[1] += bool(r["hits"])
        if r["era"] in NEW:
            b[2] += 1
            b[3] += bool(r["hits"])
    print("label: opener / +hits / opener on the target release / +hits on it")
    for k, b in sorted(by.items(), key=lambda kv: -kv[1][0]):
        print(f"  {k:10s} {b[0]:4d} {b[1]:4d} {b[2]:4d} {b[3]:4d}")
    q = [r for r in rows if r["n_sql"]]
    print("sessions with q:", len(q), " in new era:", sum(1 for r in q if r["era"] in NEW),
          " sql_score>=3:", sum(1 for r in q if r["sql_score"] >= 3),
          " sql_score>=3 new era:", sum(1 for r in q if r["sql_score"] >= 3 and r["era"] in NEW))
    print("total q calls:", sum(r["n_sql"] for r in rows), " q calls w/ >=3 features:",
          sum(1 for r in rows for s in r["sqls"] if len(s["feats"]) >= 3))

elif mode == "rank":
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    want = sys.argv[3] if len(sys.argv) > 3 else None
    sel = [r for r in rows if r["opener"] and r["hits"] and (not want or r["era"].startswith(want))]
    sel.sort(key=lambda r: (-r["strong"], -len(r["hits"])))
    for r in sel[:n]:
        print(f"{r['label']:9s} {r['session'][:8]} {r['start'][:10]} {r['era']:8.8s} prompts={r['n_prompts']:3d} hits={len(r['hits']):2d} strong={r['strong']:2d} mw={r['n_mw']:3d} sql={r['sql_score']} {r['bytes'] // 1024:6d}K")

elif mode == "census":
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 180
    out = []
    for r in rows:
        if r["opener"] and r["hits"] and r["era"] in NEW:
            for h in r["hits"]:
                t = common.scrub(h["text"]).replace("\n", " ⏎ ")
                out.append((r["start"], f"{r['label'][-2:]} {r['session'][:8]} {r['start'][5:10]} t{h['turn']}: {t[:n]}{'…' if len(t) > n else ''}"))
    for _, line in sorted(out):
        print(line)
    print(f"# {len(out)} prompts")

elif mode == "batches":
    import re
    import telemetry as tm
    nf, ns = int(sys.argv[2]), int(sys.argv[3])
    every = len(sys.argv) > 4 and sys.argv[4] == "every"
    out = os.path.join(common.work(), "batches")
    os.makedirs(out, exist_ok=True)
    HEAT = re.compile(r"[A-Z]{4,}\W+[A-Z]{3,}|\?\?|!!|(?i:\bwtf\b|fuck|\bdude\b)")

    def boilerplate(t):          # a calm, short "wrap up / new session" instruction and nothing else
        return bool(tm.WRAP.search(t)) and len(t) < 230 and not HEAT.search(t) and "?" not in t

    if every:
        allsel = sel = [r for r in rows if r["n_prompts"] > 1 and r["era"] in NEW]
    else:
        allsel = [r for r in rows if r["opener"] and r["hits"] and r["era"] in NEW]
        sel = [r for r in allsel if any(not boilerplate(h["text"]) for h in r["hits"])]
    print("new-era selected:", len(allsel), " with a substantive (non-boilerplate) hit:", len(sel),
          " wrap-up-boilerplate only:", len(allsel) - len(sel))
    # the happy path: opener-alone sessions where the tracker visibly did something
    T = {s["session"]: s for s in json.load(open(os.path.join(common.work(), "telemetry.json")))}
    solo = [r for r in rows if r["opener"] and r["era"] in NEW and r["n_prompts"] == 1 and T[r["session"]]["done"] >= 3]
    for r in solo:
        t = T[r["session"]]
        r["rich"] = len(t["verbs"]) + 3 * t["errs"].get("close-refused", 0) + 2 * sum(t["verbs"].get(v, 0) > 0 for v in ("why", "asks", "tree", "verify", "reopen", "block"))
    solo.sort(key=lambda r: -r["rich"])
    picked, per = [], Counter()
    for r in solo:
        if per[r["label"]] < 3 and len(picked) < 12:
            picked.append(r)
            per[r["label"]] += 1
    with open(os.path.join(out, "happy-01.txt"), "w") as f:
        for r in sorted(picked, key=lambda r: r["start"]):
            t = T[r["session"]]
            f.write(f"{r['session'][:8]}  {r['label']:9s} {r['start'][:10]} closed={t['done']} tracker-calls={t['calls']}\n")
    print("happy-path candidates:", len(solo), "picked:", len(picked), dict(per))
    # round-robin by repo then date so every batch sees a mix of repos and of weeks
    sel.sort(key=lambda r: (r["label"], r["start"]))
    fb = [[] for _ in range(nf)]
    for i, r in enumerate(sel):
        fb[i % nf].append(r)
    for i, b in enumerate(fb):
        with open(os.path.join(out, f"friction-{i + 1:02d}.txt"), "w") as f:
            for r in sorted(b, key=lambda r: r["start"]):
                f.write(f"{r['session'][:8]}  {r['label']:9s} {r['start'][:10]} prompts={r['n_prompts']} hits={len(r['hits'])} tracker-calls={r['n_mw']}\n")
    sq = [r for r in rows if r["sql_score"] >= 3 and r["era"] in NEW]
    sq.sort(key=lambda r: (r["label"], r["start"]))
    sb = [[] for _ in range(ns)]
    for i, r in enumerate(sq):
        sb[i % ns].append(r)
    for i, b in enumerate(sb):
        with open(os.path.join(out, f"sql-{i + 1:02d}.txt"), "w") as f:
            for r in sorted(b, key=lambda r: r["start"]):
                f.write(f"{r['session'][:8]}  {r['label']:9s} {r['start'][:10]} q-calls={r['n_sql']} top-score={r['sql_score']}\n")
    print("friction sessions:", len(sel), "→", [len(b) for b in fb])
    print("sql sessions:", len(sq), "→", [len(b) for b in sb])
