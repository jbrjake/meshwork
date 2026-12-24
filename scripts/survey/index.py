#!/usr/bin/env python3
"""Index every session transcript once. Read-only over the transcripts; writes $SURVEY_WORK/index.json.

    SURVEY_WORK=<dir outside the repo> CLAUDE_PROJECTS=<archive>/projects \\
        python3 -I scripts/survey/index.py [--era v0.5]

One record per top-level transcript: its human prompts (main chain, prompts typed mid-turn folded
in, wrappers dropped), whether the first is the standard opener, which later prompts hit the
keyword list, and every `meshwork q` call with its SQL features. The meta block carries what the
other scripts need to scrub and to date a session: a label per sibling repo, the task-id aliases,
and each repo's pin history. `--era` names the release line whose first pin splits before from on.
A transcript written to in the last fifteen minutes is a session still running, and is left out.
"""
import argparse
import glob
import json
import os
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402


def scan(path):
    prompts, queued, sqls = [], set(), []
    n_mw = 0
    first_ts = last_ts = None
    for line in open(path, encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        typ, ts = rec.get("type"), rec.get("timestamp")
        if ts:
            first_ts = first_ts or ts
            last_ts = ts
        if typ == "queue-operation" and rec.get("operation") == "enqueue":
            t = (rec.get("content") or "").strip()
            if t and t not in queued and not t.startswith(c.WRAPPERS):
                queued.add(t)
                prompts.append({"ts": ts, "text": t, "queued": True})
            continue
        content = (rec.get("message") or {}).get("content")
        if typ == "user":
            if rec.get("isMeta") or rec.get("isSidechain"):
                continue
            if isinstance(content, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in content):
                continue
            t = c.SYSREM.sub("", c.text_of(content)).strip()
            if not t or t.startswith(c.WRAPPERS) or t in queued:
                continue
            prompts.append({"ts": ts, "text": t, "queued": False})
        elif typ == "assistant":
            for b in content or []:
                if isinstance(b, dict) and b.get("type") == "tool_use" and b.get("name") == "Bash":
                    cmd = (b.get("input") or {}).get("command", "")
                    if "meshwork" in cmd:
                        n_mw += 1
                        if c.MW_Q.search(cmd):
                            feats = [k for k, rx in c.SQL_FEATURES if rx.search(cmd)]
                            sqls.append({"ts": ts, "cmd": cmd, "feats": feats, "len": len(cmd),
                                         "side": bool(rec.get("isSidechain"))})
    return prompts, sqls, n_mw, first_ts, last_ts


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--era", default="v0.5")
    a = ap.parse_args()
    rows, first_seen, live = [], {}, 0
    for d in sorted(os.listdir(c.PROJECTS)):
        dp = os.path.join(c.PROJECTS, d)
        if not os.path.isdir(dp):
            continue
        for path in sorted(glob.glob(os.path.join(glob.escape(dp), "*.jsonl"))):
            if time.time() - os.path.getmtime(path) < 900:
                live += 1
                continue
            prompts, sqls, n_mw, t0, t1 = scan(path)
            if not prompts:
                continue
            name = c.project_name(d)
            if name and t0 and t0 < first_seen.get(name, "9"):
                first_seen[name] = t0
            hits = []
            for i, p in enumerate(prompts[1:], start=2):
                kw = sorted({m.group(1).lower() for m in c.KEYWORDS.finditer(p["text"])})
                if kw:
                    hits.append({"turn": i, "kw": kw, "text": p["text"][:600]})
            rows.append({"project": d, "session": os.path.basename(path)[:-6], "path": path,
                         "bytes": os.path.getsize(path), "start": t0, "end": t1,
                         "n_prompts": len(prompts), "first": prompts[0]["text"][:300],
                         "opener": bool(c.OPENER.match(prompts[0]["text"])), "hits": hits, "n_mw": n_mw,
                         "n_sql": len(sqls), "sql_score": max((len(s["feats"]) for s in sqls), default=0),
                         "sqls": sqls})
    meta = c.derive_meta(first_seen, a.era)
    json.dump({"meta": meta, "sessions": rows}, open(os.path.join(c.work(), "index.json"), "w"))
    op = [r for r in rows if r["opener"]]
    print(f"sessions with prompts: {len(rows)}   opener: {len(op)}   opener+keyword-followup: {sum(1 for r in op if r['hits'])}"
          f"   still running, left out: {live}")
    print(f"sessions with any meshwork q: {sum(1 for r in rows if r['n_sql'])}   sql_score>=3: {sum(1 for r in rows if r['sql_score'] >= 3)}")
    print(f"repos labelled: {len(meta['labels'])}   aliases: {len(meta['aliases'])}   with a pin history: {len(meta['pins'])}"
          f"   local scrub extras: {len(meta['extra'])}")


if __name__ == "__main__":
    main()
