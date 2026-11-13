#!/usr/bin/env python3
"""Drill-downs over the sessions on the target release.

    python3 -I scripts/survey/drill.py errs      # the tracker's own error and refusal lines, normalized
    python3 -I scripts/survey/drill.py shell     # shell tools reading the store instead of the CLI
    python3 -I scripts/survey/drill.py flags     # how often each verb/flag form is used, and trimmed `show`s
    python3 -I scripts/survey/drill.py timing    # wall time of standalone close and verify calls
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
import telemetry as tm  # noqa: E402  (SHELL_READ; puts scripts/ on the path)
import mine_sessions as ms  # noqa: E402

rows = [r for r in c.sessions() if r["era"] in c.NEW]
mode = sys.argv[1] if __name__ == "__main__" and len(sys.argv) > 1 else ""
NORM = [(re.compile(r"\b[a-z]{2}-[a-z0-9]{7}\b"), "ID"), (re.compile(r"/Users/\S+"), "PATH"), (re.compile(r"\d+"), "N"),
        (re.compile(r"'[^']{0,80}'"), "'…'"), (re.compile(r"`[^`]{0,80}`"), "`…`")]


def norm(s):
    for rx, rep in NORM:
        s = rx.sub(rep, s)
    return c.scrub(s)[:150]


def calls(r):
    """yield (cmd, result_text, is_error) for every Bash call, any chain"""
    pend = {}
    for line in open(r["path"], encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        content = (rec.get("message") or {}).get("content")
        if not isinstance(content, list):
            continue
        for b in content:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                pend[b.get("id")] = (b.get("input") or {}).get("command", "")
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in pend:
                yield pend.pop(b["tool_use_id"]), ms.result_text(b.get("content")), bool(b.get("is_error"))


def timed_calls(r):
    """yield (cmd, seconds, in_background) for every Bash call whose result is in the transcript"""
    pend = {}
    for line in open(r["path"], encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        content, ts = (rec.get("message") or {}).get("content"), rec.get("timestamp")
        if not isinstance(content, list) or not ts:
            continue
        for b in content:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                inp = b.get("input") or {}
                pend[b.get("id")] = (inp.get("command", ""), ts, bool(inp.get("run_in_background")))
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in pend:
                cmd, t0, bg = pend.pop(b["tool_use_id"])
                dt = (datetime.fromisoformat(ts.replace("Z", "+00:00"))
                      - datetime.fromisoformat(t0.replace("Z", "+00:00"))).total_seconds()
                yield cmd, dt, bg


if mode == "errs":
    lines, kinds = Counter(), Counter()
    for r in rows:
        for cmd, body, is_err in calls(r):
            m = ms.MW_CMD.search(cmd)
            if not m or re.search(r"--help|\s-h\b", cmd):
                continue
            # the tracker's own refusals and errors: lines it prints with its name, or clap's
            for ln in body.splitlines():
                if re.match(r"\s*(?:meshwork: |error: |error\[)", ln) or "stays " in ln and "verify" in ln:
                    lines[norm(ln.strip())] += 1
                    kinds[m.group(1)] += 1
    print("tracker-printed error/refusal lines, new era:", sum(lines.values()), " by verb:", kinds.most_common(14))
    for ln, n in lines.most_common(70):
        print(f"{n:5d}  {ln}")

elif mode == "shell":
    tools, shapes, samples = Counter(), Counter(), {}
    for r in rows:
        for cmd, body, _ in calls(r):
            for m in tm.SHELL_READ.finditer(cmd):
                seg = cmd[m.start():].split("\n")[0][:200]
                tools[m.group(1)] += 1
                shape = ("archive" if "/archive" in seg else "live") + ":" + m.group(1)
                what = ("frontmatter-field" if re.search(r"\^(?:verify|status|title|needs|docs|to|answers|seq|category|parent|handoff|relates|from|labels)\b|'\^?---", seg)
                        else "by-id-glob" if re.search(r"docs/meshwork/(?:archive/)?[a-z]{2}-[a-z0-9]{4,7}[-*]", seg)
                        else "whole-dir" if re.search(r"docs/meshwork/?(?:archive/?)?(?:\*\.md|\s|$|\|)", seg) else "other")
                shapes[(m.group(1), what)] += 1
                samples.setdefault((m.group(1), what), []).append(c.scrub(seg))
    print("shell reads by tool:", tools.most_common())
    for (t, w), n in shapes.most_common(24):
        print(f"\n{n:5d}  {t} / {w}")
        for s in samples[(t, w)][:: max(1, len(samples[(t, w)]) // 4)][:4]:
            print("        ", s[:190])

elif mode == "flags":
    one = r"[^|;&\n]*"
    pat = {"show --docs": rf"meshwork\s+show\s{one}--docs", "show --comments": rf"meshwork\s+show\s{one}--comments",
           "show (any)": r"meshwork\s+show\s", "close --waive": rf"meshwork\s+close\s{one}--waive",
           "close --approve": rf"meshwork\s+close\s{one}--approve", "close (any)": r"meshwork\s+close\s",
           "set --seq": rf"meshwork\s+set\s{one}--seq", "set --handoff": rf"meshwork\s+set\s{one}--handoff",
           "set --verify": rf"meshwork\s+set\s{one}--verify", "set --body": rf"meshwork\s+set\s{one}--body",
           "add --to": rf"meshwork\s+add\s{one}--to\s", "add --answers": rf"meshwork\s+add\s{one}--answers",
           "add --batch": rf"meshwork\s+add\s{one}--batch", "add --from": rf"meshwork\s+add\s{one}--from",
           "add --needs": rf"meshwork\s+add\s{one}--needs", "add --parent": rf"meshwork\s+add\s{one}--parent",
           "add --seq": rf"meshwork\s+add\s{one}--seq", "add (any)": r"meshwork\s+add\s",
           "block": r"meshwork\s+block\s", "drop": r"meshwork\s+drop\s", "drop --reason": rf"meshwork\s+drop\s{one}--reason",
           "dep add": r"meshwork\s+dep\s+add", "lint --fix": rf"meshwork\s+lint\s{one}--fix",
           "lint --explain": rf"meshwork\s+lint\s{one}--explain", "ready --all": rf"meshwork\s+ready\s{one}--all",
           "prime (rerun)": r"meshwork\s+prime\b", "stats": r"meshwork\s+(?:portfolio\s+)?stats\b",
           "asks": r"meshwork\s+asks\b", "--json": rf"meshwork\s{one}--json"}
    pat = {k: re.compile(v) for k, v in pat.items()}
    flags, sess, trim, loops = Counter(), Counter(), Counter(), 0
    for r in rows:
        seen = set()
        for cmd, _, _ in calls(r):
            if "meshwork" not in cmd:
                continue
            for k, rx in pat.items():
                n = len(rx.findall(cmd))
                if n:
                    flags[k] += n
                    seen.add(k)
            for m in re.finditer(r"meshwork\s+show\s+\S+([^\n;&]*)", cmd):
                t = re.search(r"\|\s*(head|sed|grep|tail|awk|cut)\b", m.group(1))
                if t:
                    trim[t.group(1)] += 1
            if re.search(r"for\s+\w+\s+in\s[^;]+;\s*do[^\n]*meshwork\s+(show|q|close|comment|set|start|verify|reopen)", cmd):
                loops += 1
        for k in seen:
            sess[k] += 1
    for k in pat:
        print(f"{k:18s} {flags[k]:5d} calls in {sess[k]:4d} of {len(rows)} sessions")
    print("show piped through a trimmer:", sum(trim.values()), dict(trim))
    print("shell for-loops over ids calling a verb:", loops)

elif mode == "timing":
    heavy = re.compile(r"(?:^|[;&|(]\s*)(?:cargo|git\s+(?:commit|push)|\.?/?scripts/|\./[\w-]+\.sh|make|npm|pytest|python3?\s+\S+\.py|sleep)\b")
    verb = re.compile(r"meshwork\s+(close|verify)\b")
    dur, bg, multi = {"close": [], "verify": []}, 0, 0
    for r in rows:
        for cmd, dt, in_bg in timed_calls(r):
            m = verb.search(cmd)
            if not m:
                continue
            if in_bg:
                bg += 1
            elif heavy.search(cmd):
                continue
            elif len(verb.findall(cmd)) > 1 or re.search(r"for\s+\w+\s+in", cmd):
                multi += 1
            else:
                dur[m.group(1)].append(dt)
    for v, xs in dur.items():
        xs.sort()
        p = lambda f: xs[min(len(xs) - 1, int(f * len(xs)))] if xs else 0
        print(f"{v:7s} standalone n={len(xs):5d} median {p(.5):6.1f}s p75 {p(.75):6.1f}s p90 {p(.9):7.1f}s p99 {p(.99):7.1f}s "
              f"max {max(xs, default=0):6.0f}s  >60s: {sum(1 for x in xs if x > 60)}  >300s: {sum(1 for x in xs if x > 300)}")
    print("launched in background:", bg, " commands with several closes (excluded):", multi)
