#!/usr/bin/env python3
"""Tabulate and print the analysts' records in $SURVEY_WORK/out.

    python3 -I scripts/survey/aggregate.py counts                   # records by code, remedy, shape
    python3 -I scripts/survey/aggregate.py families                 # incidents per family, secondary codes included
    python3 -I scripts/survey/aggregate.py cat <CODE> [min_heat]    # the records of one code, hottest first
    python3 -I scripts/survey/aggregate.py sql | happy | notes
    python3 -I scripts/survey/aggregate.py leak [file …]            # scan outputs (or the files named) for names and ids
"""
import glob
import json
import os
import sys
from collections import Counter, defaultdict

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common  # noqa: E402

OUT = os.path.join(common.work(), "out")


def load(prefix):
    recs, bad = [], 0
    for p in sorted(glob.glob(os.path.join(OUT, prefix + "-*.jsonl"))):
        for i, line in enumerate(open(p, encoding="utf-8")):
            line = line.strip()
            if not line:
                continue
            try:
                r = json.loads(line)
                r["_b"] = os.path.basename(p)[:-6]
                recs.append(r)
            except Exception:
                bad += 1
    return recs, bad


mode = sys.argv[1]
if mode == "counts":
    F, bad = load("friction")
    print(f"friction records: {len(F)} (unparseable lines {bad}) from {len({r['_b'] for r in F})} batches; sessions: {len({r.get('s') for r in F})}")
    cats = Counter(r.get("cat") for r in F)
    sess = defaultdict(set)
    heat = defaultdict(list)
    for r in F:
        sess[r.get("cat")].add(r.get("s"))
        heat[r.get("cat")].append(int(r.get("heat") or 0))
        if r.get("cat2"):
            sess[r["cat2"] + "(2nd)"].add(r.get("s"))
    print("code  records sessions heat>=2 mean-heat")
    for c, n in cats.most_common():
        h = heat[c]
        print(f"  {c:3s} {n:6d} {len(sess[c]):8d} {sum(1 for x in h if x >= 2):7d} {sum(h) / len(h):9.2f}")
    print("secondary codes:", {k: len(v) for k, v in sess.items() if k.endswith("(2nd)")})
    print("remedy:", Counter(r.get("remedy") for r in F if r.get("cat") not in ("K", "P")).most_common())
    print("remedy at heat>=2:", Counter(r.get("remedy") for r in F if r.get("cat") not in ("K", "P") and int(r.get("heat") or 0) >= 2).most_common())
    print("conf:", Counter(r.get("conf") for r in F).most_common())
    print("lever given (non-none) by code:", {c: sum(1 for r in F if r.get("cat") == c and (r.get("lever") or "none").lower() != "none") for c in cats})
    tracker = [r for r in F if r.get("cat") not in ("K", "P")]
    print(f"tracker-related incidents: {len(tracker)} in {len({r['s'] for r in tracker})} sessions; K-only sessions: {len({r['s'] for r in F if r.get('cat') == 'K'} - {r['s'] for r in tracker})}")
    S, bad = load("sql")
    print(f"\nsql records: {len(S)} (bad {bad}); sessions {len({r.get('s') for r in S})}")
    print("shape:", Counter(r.get("shape") for r in S).most_common())
    print("directed_work:", Counter(bool(r.get("directed_work")) for r in S).most_common(), " interest:", sorted(Counter(r.get("interest") for r in S).items(), key=str))
    print("tries>1:", sum(1 for r in S if int(r.get("tries") or 1) > 1), " with errors noted:", sum(1 for r in S if (r.get("errors") or "").strip() not in ("", "none")))
    rel = Counter(x for r in S for x in (r.get("relations") or []))
    print("relations:", rel.most_common())
    H, bad = load("happy")
    print(f"\nhappy records: {len(H)} (bad {bad}); kinds {Counter(r.get('kind') for r in H).most_common()}")

elif mode == "cat":
    F, _ = load("friction")
    code = sys.argv[2]
    mh = int(sys.argv[3]) if len(sys.argv) > 3 else 0
    rs = [r for r in F if (r.get("cat") == code or r.get("cat2") == code) and int(r.get("heat") or 0) >= mh]
    rs.sort(key=lambda r: -int(r.get("heat") or 0))
    for r in rs:
        print(f"[{r.get('s')} {r.get('repo', '')[-1:]} {r.get('date')} t{r.get('turn')} h{r.get('heat')} {r.get('conf')} →{r.get('remedy')}] {r.get('sub')}")
        print(f"   what: {r.get('what')}")
        if code != "P":
            print(f"   gap:  {r.get('tool_gap')}")
            print(f"   lever: {r.get('lever')}")
        if r.get("quote"):
            print(f"   “{r.get('quote')}”")
        if code == "P" and r.get("verb"):
            print(f"   verb: {r.get('verb')}")

elif mode == "sql":
    S, _ = load("sql")
    want = sys.argv[2] if len(sys.argv) > 2 else None
    S.sort(key=lambda r: (-int(r.get("interest") or 0), r.get("shape") or ""))
    for r in S:
        if want and r.get("shape") != want:
            continue
        print(f"[{r.get('s')} {r.get('repo', '')[-1:]} {r.get('date')} i{r.get('interest')} {r.get('shape')} tries={r.get('tries')} directed={r.get('directed_work')}] {r.get('question')}")
        print(f"   then: {r.get('then')}")
        print(f"   gap:  {r.get('verb_gap')}" + (f"   errors: {r.get('errors')}" if (r.get('errors') or '').strip() not in ('', 'none') else ""))
        if int(r.get("interest") or 0) >= 2:
            print(f"   sql:  {(r.get('sql') or '')[:420]}")

elif mode == "happy":
    H, _ = load("happy")
    for k in ("shape", "helped", "friction"):
        print(f"\n##### {k}")
        for r in H:
            if r.get("kind") == k:
                print(f"[{r.get('s')} {r.get('repo', '')[-1:]} {r.get('date')} {r.get('verb')}] {r.get('what')}" + (f"  → lever: {r.get('lever')}" if (r.get("lever") or "none").lower() != "none" else "") + (f"  “{r.get('quote')}”" if r.get("quote") else ""))

elif mode == "notes":
    for p in sorted(glob.glob(os.path.join(OUT, "*.notes.md"))):
        print(f"\n########## {os.path.basename(p)}")
        print(open(p, encoding="utf-8").read().strip())

elif mode == "families":
    F, _ = load("friction")
    T = [r for r in F if r.get("cat") not in ("K", "P")]
    heat = lambda r: int(r.get("heat") or 0)
    fam = [("session boundary", "A"), ("filing instead of finishing / close integrity", "BI"),
           ("asks", "D"), ("priority and focus", "F"), ("director decision", "E"), ("task content not read", "G"),
           ("missing edge", "C"), ("wrong ledger", "H"), ("tool mechanics", "J")]
    print(f"{'family':48s} incidents sessions heat>=2 heat3")
    for name, codes in fam:
        rs = [r for r in T if r.get("cat") in codes or (r.get("cat2") and r["cat2"] in codes)]
        print(f"{name:48s} {len(rs):9d} {len({r['s'] for r in rs}):8d} {sum(1 for r in rs if heat(r) >= 2):7d} {sum(1 for r in rs if heat(r) == 3):5d}")
    print("not about the tracker:", sum(1 for r in F if r.get("cat") == "K"), " helped:", sum(1 for r in F if r.get("cat") == "P"))

elif mode == "leak":
    rx, idrx = common.leak_patterns()
    files = sys.argv[2:] or sorted(glob.glob(os.path.join(OUT, "*.jsonl")) + glob.glob(os.path.join(OUT, "*.notes.md")))
    for p in files:
        t = open(p, encoding="utf-8").read()
        hits = sorted(set(m.group(0).lower() for m in rx.finditer(t))) + (sorted(set(idrx.findall(t))) if idrx else [])
        print(os.path.basename(p), "LEAK" if hits else "clean", hits[:12])
