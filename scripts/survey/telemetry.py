#!/usr/bin/env python3
"""Per-session tracker telemetry over the archive, split by era. Read-only.

    python3 -I scripts/survey/telemetry.py build     # scan every indexed transcript -> $SURVEY_WORK/telemetry.json
    python3 -I scripts/survey/telemetry.py report    # before/on tables and the opener cohort

Counts per session: verbs, --help probes, verbs that do not exist, errors by kind, hand-edits and
shell reads of the store, harness-todo and memory-file writes, skill loads, tasks closed, and — at
each human prompt — context tokens, tasks closed and tool calls so far. Reuses the regexes of
scripts/mine_sessions.py.
"""
import json
import os
import re
import sys
from collections import Counter

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402
sys.path.insert(1, c.SCRIPTS)
import mine_sessions as ms  # noqa: E402  (regexes only)

SURFACE = {"init", "add", "set", "show", "comment", "attach", "start", "block", "drop", "reopen", "close",
           "verify", "dep", "cover", "spec", "ready", "blocked", "tree", "why", "q", "search", "stats", "asks",
           "prime", "lint", "mirror", "portfolio", "import", "help"}
POINTERS = {"inbox", "addressed"}          # typed-wrong verbs the binary answers with a pointer since 0.5.0
SHELL_READ = re.compile(r"(?:^|[;&|(]\s*)(grep|rg|cat|head|tail|sed|awk|ls|find|wc)\b[^\n;&|]*docs/meshwork(?:/|\b)(?!meshwork\b)")
WRAP = re.compile(r"\bwrap\w*\s+(?:\w+\s+){0,2}up\b|\b(?:new|fresh|clean)\s+sess\w+|\bpaus\w+\b.{0,40}\bsess\w+"
                  r"|\b(?:don'?t|not|never|rather than|instead of|before)\s+(?:to\s+)?(?:pick\w*\s+up|start\w*|tak\w+\s+on)\b", re.I)
SHADOW = {"TaskCreate", "TaskUpdate", "TodoWrite"}
MEM = re.compile(r"/memory/[\w.-]+\.md$")
DONE = re.compile(r"→done\b")
TALLY = re.compile(r"this session: \d+ filed, (\d+) closed")      # close's own count, the last line it prints
REFUSE = re.compile(r"stays (?:open|doing|blocked)|refus\w+", re.I)


def scan(r):
    s = {"session": r["session"], "label": r["label"], "era": r["era"], "start": r["start"], "end": r["end"],
         "opener": r["opener"], "verbs": Counter(), "help": Counter(), "unknown": Counter(), "errs": Counter(),
         "err_lines": [], "hand_edit": 0, "shell_read": 0, "shadow": 0, "mem_write": 0, "skill": 0, "calls": 0,
         "done": 0, "prompts": [], "ctx_max": 0, "prime": 0, "refused": 0, "tools": 0,
         "handoffs": 0, "adds": 0, "read_store": 0, "show_docs": 0, "mem_files": [], "skill_bytes": 0, "piped": 0}
    tool, queued, ctx, starts, turn = {}, set(), 0, 0, 0
    for line in open(r["path"], encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        typ, ts = rec.get("type"), rec.get("timestamp") or ""
        if typ == "attachment" and str((rec.get("attachment") or {}).get("command", "")).endswith("prime"):
            s["prime"] += 1
            continue
        if typ == "queue-operation" and rec.get("operation") == "enqueue":
            t = (rec.get("content") or "").strip()
            if t and t not in queued and not t.startswith(c.WRAPPERS):
                queued.add(t)
                turn += 1
                s["prompts"].append({"turn": turn, "ts": ts, "text": t[:500], "ctx": ctx, "done": s["done"], "starts": starts,
                                     "tools": s["tools"], "handoffs": s["handoffs"], "adds": s["adds"]})
            continue
        if typ not in ("user", "assistant"):
            continue
        msg = rec.get("message") or {}
        content = msg.get("content")
        side = bool(rec.get("isSidechain"))
        if typ == "user":
            if isinstance(content, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in content):
                for b in content:
                    if isinstance(b, dict) and b.get("type") == "tool_result" and tool.get(b.get("tool_use_id")):
                        body = ms.result_text(b.get("content"))
                        s["done"] += len(DONE.findall(body))
                        for n in TALLY.findall(body):          # a close piped through `tail` shows only this line
                            s["done"] = max(s["done"], int(n))
                        k = ms.classify_error(body) if (b.get("is_error") or "meshwork:" in body or "error" in body[:400].lower()) else None
                        if k and tool[b.get("tool_use_id")] != "help":
                            s["errs"][k[0]] += 1
                            if len(s["err_lines"]) < 12:
                                s["err_lines"].append(k[1])
                continue
            if rec.get("isMeta") and not side:
                t = c.text_of(content)
                if t.startswith("Base directory for this skill:") and "meshwork" in t[:200]:
                    s["skill_bytes"] += len(t)
            if rec.get("isMeta") or side:
                continue
            t = c.SYSREM.sub("", c.text_of(content)).strip()
            if not t or t.startswith(c.WRAPPERS) or t in queued:
                continue
            turn += 1
            s["prompts"].append({"turn": turn, "ts": ts, "text": t[:500], "ctx": ctx, "done": s["done"], "starts": starts,
                                 "tools": s["tools"], "handoffs": s["handoffs"], "adds": s["adds"]})
            continue
        if not side:
            u = msg.get("usage") or {}
            tok = (u.get("input_tokens") or 0) + (u.get("cache_read_input_tokens") or 0) + (u.get("cache_creation_input_tokens") or 0)
            if tok:
                ctx = tok
                s["ctx_max"] = max(s["ctx_max"], tok)
        for b in content or []:
            if not (isinstance(b, dict) and b.get("type") == "tool_use"):
                continue
            s["tools"] += 1
            name, inp = b.get("name", ""), b.get("input") or {}
            if name in SHADOW:
                s["shadow"] += 1
            elif name == "Skill" and "meshwork" in (inp.get("skill") or ""):
                s["skill"] += 1
            elif name == "Read" and ms.STORE_PATH.search(inp.get("file_path", "")):
                s["read_store"] += 1
            elif name in ("Edit", "Write", "MultiEdit"):
                p = inp.get("file_path", "")
                if ms.STORE_PATH.search(p):
                    s["hand_edit"] += 1
                elif MEM.search(p):
                    s["mem_write"] += 1
                    if name == "Write" and not p.endswith("MEMORY.md"):
                        s["mem_files"].append(turn)
            elif name == "Bash":
                cmd = inp.get("command", "")
                hits = list(ms.MW_CMD.finditer(cmd))
                if hits:
                    s["calls"] += len(hits)
                    s["piped"] += bool(re.search(r"meshwork\s[^\n]*\|\s*(?:tail|head)\b", cmd))
                    s["handoffs"] += len(re.findall(r"meshwork\s+set\s[^|;&\n]*--handoff", cmd))
                    s["adds"] += len(re.findall(r"meshwork\s+add\s", cmd))
                    s["show_docs"] += len(re.findall(r"meshwork\s+show\s[^|;&\n]*--docs", cmd))
                    kind = "call"
                    for m in hits:
                        v, sub = m.group(1), m.group(2)
                        if v in ("--help", "-h") or re.search(r"\s(?:--help|-h)\b", cmd[m.start():m.end() + 40]):
                            s["help"][v if v not in ("--help", "-h") else "(top)"] += 1
                            kind = "help"
                        elif v == "portfolio":
                            s["verbs"]["portfolio " + (sub or "?")] += 1
                        elif v in SURFACE:
                            s["verbs"][v] += 1
                            starts += v == "start"
                        elif v not in ("--version", "-V"):
                            s["unknown"][v] += 1
                    tool[b.get("id")] = kind
                if ms.HEREDOC_STORE.search(cmd):
                    s["hand_edit"] += 1
                if SHELL_READ.search(cmd):
                    s["shell_read"] += 1
    for k in ("verbs", "help", "unknown", "errs"):
        s[k] = dict(s[k])
    return s


def pct(a, b):
    return f"{100 * a / b:.1f}%" if b else "–"


def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else 0


def report():
    T = json.load(open(os.path.join(c.work(), "telemetry.json")))
    print("target release line:", c.meta()["era"])
    groups = {"before": [s for s in T if s["era"] == "before"],
              "on": [s for s in T if s["era"] in c.NEW]}
    for name, G in groups.items():
        used = [s for s in G if s["calls"]]
        calls = sum(s["calls"] for s in G)
        verbs, helps, unk, errs = Counter(), Counter(), Counter(), Counter()
        for s in G:
            verbs.update(s["verbs"]); helps.update(s["help"]); unk.update(s["unknown"]); errs.update(s["errs"])
        he, sr = sum(s["hand_edit"] for s in G), sum(s["shell_read"] for s in G)
        writes = sum(verbs[v] for v in ("add", "set", "comment"))
        print(f"\n===== {name}: {len(G)} sessions ({min(s['start'] for s in G)[:10]} → {max(s['start'] for s in G)[:10]}), {len(used)} used meshwork, {calls} calls")
        print(f"  --help probes: {sum(helps.values())} ({pct(sum(helps.values()), calls)} of calls)  top: {helps.most_common(8)}")
        print(f"  errors: {sum(errs.values())} ({pct(sum(errs.values()), calls)})  kinds: {errs.most_common(10)}")
        print(f"  unknown verbs: {sum(unk.values())}  {unk.most_common(12)}")
        print(f"  hand-edits of task files: {he} in {sum(1 for s in G if s['hand_edit'])} sessions; CLI field writes {writes}; hand share {pct(he, he + writes)}")
        print(f"  shell reads of the store: {sr} in {sum(1 for s in G if s['shell_read'])} sessions; search calls {verbs['search']} (+{verbs['portfolio search']} portfolio)")
        print(f"  skill loaded in {sum(1 for s in used if s['skill'])} of {len(used)} using sessions ({pct(sum(1 for s in used if s['skill']), len(used))})")
        print(f"  harness todo tool: {sum(s['shadow'] for s in G)} calls in {sum(1 for s in G if s['shadow'])} sessions; memory writes {sum(s['mem_write'] for s in G)} in {sum(1 for s in G if s['mem_write'])} sessions")
        print(f"  start {verbs['start']} / close {verbs['close']} (ratio {verbs['start'] / max(verbs['close'], 1):.2f}); tasks closed (→done lines) {sum(s['done'] for s in G)}")
        print("  verbs:", verbs.most_common(40))
    # the opener cohort, new era
    G = [s for s in groups["on"] if s["opener"]]
    print(f"\n===== opener cohort, on: {len(G)} sessions")
    solo = [s for s in G if len(s["prompts"]) == 1]
    print(f"  ran on the opener alone (no second prompt): {len(solo)} ({pct(len(solo), len(G))})")
    wrap = []
    for s in G:
        ws = [p for p in s["prompts"][1:] if WRAP.search(p["text"])]
        if ws:
            wrap.append((s, ws))
    print(f"  sessions with a wrap-up / new-session prompt: {len(wrap)} ({pct(len(wrap), len(G))}); such prompts: {sum(len(w) for _, w in wrap)}")
    only = [s for s, ws in wrap if len(s["prompts"]) - 1 == len(ws)]
    print(f"    of those, sessions whose ONLY follow-ups were wrap-up prompts: {len(only)}")
    first = [ws[0] for _, ws in wrap]
    cx = [p["ctx"] for p in first if p["ctx"]]
    print(f"    context at first wrap-up prompt (tokens): p25 {q(cx, .25):,}  median {q(cx, .5):,}  p75 {q(cx, .75):,}  p90 {q(cx, .9):,}  n={len(cx)}")
    dn = [p["done"] for p in first]
    print(f"    tasks closed before first wrap-up prompt: {dict(sorted(Counter(min(d, 6) for d in dn).items()))} (6 = 6+)")
    rep = sum(1 for _, ws in wrap if len(ws) > 1)
    print(f"    sessions where the wrap-up had to be said more than once: {rep}")
    more_starts = 0
    for s, ws in wrap:
        # starts recorded at the last prompt undercount; compare total start verbs with starts seen at the wrap prompt
        if s["verbs"].get("start", 0) - ws[0]["starts"] > 0:
            more_starts += 1
    print(f"    sessions that ran `start` again after the first wrap-up prompt: {more_starts}")
    cm = [s["ctx_max"] for s in G if s["ctx_max"]]
    print(f"  peak context, all opener sessions: median {q(cm, .5):,}  p75 {q(cm, .75):,}  p90 {q(cm, .9):,}")
    cs = [s["ctx_max"] for s in solo if s["ctx_max"]]
    print(f"  peak context, opener-alone sessions: median {q(cs, .5):,}  p75 {q(cs, .75):,}  p90 {q(cs, .9):,}")
    print(f"  tasks closed per opener session: median {q([s['done'] for s in G], .5)}  p75 {q([s['done'] for s in G], .75)}  p90 {q([s['done'] for s in G], .9)}")
    print(f"  tasks closed per opener-alone session: median {q([s['done'] for s in solo], .5)}  p90 {q([s['done'] for s in solo], .9)}")
    by_month = Counter(); wrap_month = Counter()
    for s in G:
        by_month[s["start"][:7]] += 1
    for s, _ in wrap:
        wrap_month[s["start"][:7]] += 1
    print("  wrap-up share by month:", {m: f"{wrap_month[m]}/{by_month[m]}" for m in sorted(by_month)})


if __name__ == "__main__":
    if sys.argv[1] == "build":
        out = [scan(r) for r in c.sessions()]
        json.dump(out, open(os.path.join(c.work(), "telemetry.json"), "w"))
        print("scanned", len(out))
    else:
        report()
