#!/usr/bin/env python3
"""`meshwork q` usage on the target release: feature mix, tables and views named, coarse shapes,
and the richest distinct queries (scrubbed).

    python3 -I scripts/survey/sql.py summary
    python3 -I scripts/survey/sql.py top [N] [clip]
"""
import os
import re
import sys
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common  # noqa: E402

rows = [r for r in common.sessions() if r["era"] in common.NEW]
VIEWS = ["clock", "events", "spans", "facts", "graph", "asks", "mentions", "lineage", "attention", "sessions",
         "flow", "hazard", "pulse", "upstream"]
TABLES = ["tasks", "edges", "labels", "comments", "log", "repos", "covers"]
FROM = re.compile(r"\b(?:from|join)\s+([a-z_]+)", re.I)
mode = sys.argv[1]
qs = [(r, s) for r in rows for s in r["sqls"]]

if mode == "summary":
    print(f"new-era sessions: {len(rows)}; with any q: {sum(1 for r in rows if r['n_sql'])}; q calls: {len(qs)}; portfolio q: {sum(1 for _, s in qs if re.search(r'portfolio\s+q', s['cmd']))}")
    print("feature mix:", Counter(f for _, s in qs for f in s["feats"]).most_common())
    print("feature-count histogram:", dict(sorted(Counter(len(s["feats"]) for _, s in qs).items())))
    rel = Counter()
    for _, s in qs:
        for m in FROM.finditer(s["cmd"]):
            n = m.group(1).lower()
            if n in VIEWS or n in TABLES:
                rel[n] += 1
    print("relations named in FROM/JOIN:", rel.most_common())
    print("sessions naming a derived view:", sum(1 for r in rows if any(any(m.group(1).lower() in VIEWS for m in FROM.finditer(s["cmd"])) for s in r["sqls"])))
    # the plain lookups that could be a verb
    shapes = Counter()
    for _, s in qs:
        c = s["cmd"].lower()
        if re.search(r"where\s+(?:t\.)?id\s*(?:=|in)\s*", c) and not s["feats"]:
            shapes["by-id field lookup (no join/agg)"] += 1
        elif "status" in c and "count(" in c and "group by" in c:
            shapes["count by status/category"] += 1
        elif re.search(r"like\s+'%", c):
            shapes["LIKE text match"] += 1
        elif "kind" in c and "edges" in c:
            shapes["edge walk"] += 1
        else:
            shapes["other"] += 1
    print("coarse shapes:", shapes.most_common())
    loops = sum(1 for _, s in qs if re.search(r"\bfor\s+\w+\s+in\b.*\bq\b", s["cmd"], re.S))
    print("q inside a shell for-loop:", loops)
else:
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 14
    clipn = int(sys.argv[3]) if len(sys.argv) > 3 else 900
    seen, out = set(), []
    for r, s in sorted(qs, key=lambda x: (-len(x[1]["feats"]), -x[1]["len"])):
        key = re.sub(r"\s+", " ", s["cmd"])[:120]
        if key in seen:
            continue
        seen.add(key)
        out.append((r, s))
        if len(out) == n:
            break
    for r, s in out:
        print(f"\n--- {r['label']} {r['session'][:8]} {r['start'][:10]} feats={s['feats']} len={s['len']}")
        print(common.scrub(s["cmd"])[:clipn])
