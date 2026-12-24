#!/usr/bin/env python3
"""Every session of an adopting repo against the release line its repo had pinned. Read-only.

    python3 -I scripts/survey/versions.py build     # busywork, tokens, the session-start read -> $SURVEY_WORK/versions.json
    python3 -I scripts/survey/versions.py report    # the per-release tables (needs telemetry.json too)
    python3 -I scripts/survey/versions.py repos     # the same measures per repo, before meshwork and on each line
    python3 -I scripts/survey/versions.py models    # the two latest lines split by the model a session ran
    python3 -I scripts/survey/versions.py pairs     # each repo on the two latest lines, side by side
    python3 -I scripts/survey/versions.py weight    # where the tracker's bytes come from on the latest line
    python3 -I scripts/survey/versions.py stores    # what the stores hold, by the line a task was filed on

A session's line is the last value its repo's `.meshwork-version` held when the session started:
`pre` before the repo had a pin or a store, `0.1` … `0.6` after. This checkout builds from source
and is left out. Busywork is scripts/busywork-tokens.py's measure, unchanged: every tracker-related
byte a session put in context, counted once (flat) and weighted by the requests it rode on
(compounded). Fresh tokens are scripts/mine_cost.py's: input + cache-creation + output.
"""
import importlib.util
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from datetime import datetime, timezone

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402
import telemetry as tm  # noqa: E402
sys.path.insert(1, c.SCRIPTS)
import mine_cost as mc  # noqa: E402
import mine_sessions as ms  # noqa: E402

_spec = importlib.util.spec_from_file_location("busywork", os.path.join(c.SCRIPTS, "busywork-tokens.py"))
bw = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(bw)

ORDER = ["pre", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6"]
ONBOARD_CALLS = 5          # the README's window: tracker reads within a session's first five tool calls


def store_first(repo_dir):
    out = subprocess.run(["git", "-C", repo_dir, "log", "--diff-filter=A", "--format=%cI", "--reverse", "--",
                          "docs/meshwork"], capture_output=True, text=True).stdout.split()
    return datetime.fromisoformat(out[0]).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M") if out else None


def vkey(v):
    return tuple(int(x) for x in re.findall(r"\d+", v)[:3])


def liner():
    """-> f(session row) = 'pre' | '0.N' | None (not an adopter, this checkout, or unpinned)."""
    m = c.meta()
    by_label = {"repo-" + lab: n for n, lab in m["labels"].items()}
    by_label["portfolio"] = "portfolio"
    adopt = {}
    for n, hist in m["pins"].items():
        first = store_first(os.path.join(c.CODE_ROOT, n))
        adopt[n] = min(hist[0][0], first or hist[0][0])

    def line(r):
        name = by_label.get(r["label"])
        hist = m["pins"].get(name)
        if not hist:
            return None
        start, cur, at = r["start"][:16], None, None
        for when, v in hist:
            if when <= start and (when != at or vkey(v) > vkey(cur)):
                cur, at = v, when
        if cur:
            return "%d.%d" % vkey(cur)[:2]
        return "pre" if start < adopt[name] else None
    return line


def onboarding(path):
    """(bytes the session read about its tracker at the start, bytes of an injected prime, question-tool calls)."""
    n_calls, early, read, prime, asks, models = 0, {}, 0, 0, 0, Counter()
    for line_ in open(path, encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line_)
        except Exception:
            continue
        typ = rec.get("type")
        if typ == "attachment":
            a = rec.get("attachment") or {}
            body = a.get("content")
            if isinstance(body, str) and a.get("type") == "hook_success" and "SessionStart" in (a.get("hookName") or "") \
                    and bw.PAT.search(body) and n_calls <= ONBOARD_CALLS:
                read += len(body)
                if str(a.get("command", "")).endswith("prime") and not prime:
                    prime = len(body)
            continue
        if typ not in ("user", "assistant") or rec.get("isSidechain"):
            continue
        if typ == "assistant":
            models[re.sub(r"-\d{8}$", "", (rec.get("message") or {}).get("model") or "?")] += 1
        for b in (rec.get("message") or {}).get("content") or []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use":
                n_calls += 1
                asks += b.get("name") == "AskUserQuestion"
                if n_calls <= ONBOARD_CALLS and bw.PAT.search(bw.call_target(b.get("input") or {})):
                    early[b.get("id")] = True
            elif b.get("type") == "tool_result" and early.pop(b.get("tool_use_id"), None):
                read += sum(len(ch) for ch in bw.chunks(b.get("content")))
    return read, prime, asks, (models.most_common(1)[0][0] if models else "?")


def build():
    line = liner()
    out = []
    for r in c.sessions():
        ln = line(r)
        if ln is None:
            continue
        s = bw.analyze(r["path"])
        p = mc.price_session(r["path"])
        read, prime, asks, model = onboarding(r["path"])
        out.append({"session": r["session"], "label": r["label"], "line": ln, "start": r["start"],
                    "busy": s.busy, "total": s.total, "turned": s.turned, "replay": s.replay, "turns": s.turns,
                    "fresh": mc.fresh(p["main"]) + mc.fresh(p["side"]), "msgs": p["msgs"], "subagents": p["subagents"],
                    "onboard": read, "prime_bytes": prime, "ask_tool": asks, "model": model})
    json.dump(out, open(os.path.join(c.work(), "versions.json"), "w"))
    print("built", len(out), dict(Counter(x["line"] for x in out)))


def load():
    V = {x["session"]: x for x in json.load(open(os.path.join(c.work(), "versions.json")))}
    T = [s for s in json.load(open(os.path.join(c.work(), "telemetry.json"))) if s["session"] in V]
    for s in T:
        s.update({k: v for k, v in V[s["session"]].items() if k not in ("session", "label", "start")})
        later = s["prompts"][1:]
        s["later"] = len(later)
        s["wrap"] = [p for p in later if tm.WRAP.search(p["text"])]
        s["heated"] = sum(1 for p in later if ms.is_heated(p["text"]))
    return T


def med(xs):
    xs = sorted(xs)
    return xs[len(xs) // 2] if xs else 0


def pct(a, b, nd=1):
    return f"{100 * a / b:.{nd}f}%" if b else "–"


def k(n):
    return f"{n / 1e6:.2f}M" if n >= 1e6 else f"{n / 1e3:.1f}K" if n >= 1e3 else str(int(n))


def table(title, cols, rows):
    print(f"\n### {title}\n")
    print("| | " + " | ".join(cols) + " |")
    print("|---|" + "---:|" * len(cols))
    for name, cells in rows:
        print(f"| {name} | " + " | ".join(str(x) for x in cells) + " |")


def measures(G):
    """Every measure of one group of sessions, as {row name: cell}."""
    used = [s for s in G if s["calls"]]
    calls = sum(s["calls"] for s in G)
    verbs, helps, unk, errs = Counter(), Counter(), Counter(), Counter()
    for s in G:
        verbs.update(s["verbs"]); helps.update(s["help"]); unk.update(s["unknown"]); errs.update(s["errs"])
    he = sum(s["hand_edit"] for s in G)
    writes = sum(verbs[v] for v in ("add", "set", "comment"))
    op = [s for s in G if s["opener"]]
    wr = [s for s in op if s["wrap"]]
    cx = [s["wrap"][0]["ctx"] for s in wr if s["wrap"][0]["ctx"]]
    closing = [s for s in G if s["done"]]
    m = {
        "sessions": len(G),
        "repos": len({s["label"] for s in G}),
        "from → to": f"{min(s['start'] for s in G)[5:10]} → {max(s['start'] for s in G)[5:10]}" if G else "–",
        "the model most sessions ran": "{} ({})".format(*[(m, pct(n, len(G), 0)) for m, n in Counter(s["model"] for s in G).most_common(1)][0]),
        "skill loads per session that loaded it, median": med([s["skill"] for s in used if s["skill"]]),
        "skill text loaded per session, median bytes": med([s["skill_bytes"] for s in used if s["skill_bytes"]]) or "–",
        "sessions that piped a tracker command through `tail` or `head`": pct(sum(1 for s in used if s["piped"]), len(used), 0),
        "sessions that ran a tracker command": f"{len(used)} ({pct(len(used), len(G), 0)})",
        "tracker commands": calls,
        "tracker commands per session, median": med([s["calls"] for s in used]),
        "tracker share of all tool calls": pct(calls, sum(s["tools"] for s in used)),
        "`--help` probes, share of commands": pct(sum(helps.values()), calls),
        "commands ending in an error": pct(sum(errs.values()), calls),
        "verbs that do not exist, per 1,000 commands": f"{1000 * sum(unk.values()) / calls:.1f}" if calls else "–",
        "hand-edits of task files, share of store writes": f"{pct(he, he + writes)} ({he})",
        "shell reads of the store, per 100 sessions": f"{100 * sum(s['shell_read'] for s in G) / len(used):.0f}" if used else "–",
        "skill loaded, of sessions that used the tracker": pct(sum(1 for s in used if s["skill"]), len(used), 0),
        "sessions with a digest injected at start": pct(sum(1 for s in G if s["prime_bytes"]), len(G), 0),
        "harness todo tool used beside the store, sessions": pct(sum(1 for s in G if s["shadow"]), len(G), 0),
        "`start` per `close`": f"{verbs['start'] / verbs['close']:.2f}" if verbs["close"] else "–",
        "`show --docs` per `start`": f"{sum(s['show_docs'] for s in G) / verbs['start']:.2f}" if verbs["start"] else "–",
        "sessions that wrote a handoff": pct(sum(1 for s in used if s["handoffs"]), len(used), 0),
        "sessions that closed a task": pct(len(closing), len(G), 0),
        "tasks closed per session, median / p90": f"{med([s['done'] for s in G])} / {tm.q([s['done'] for s in G], .9)}",
        "opener sessions": len(op),
        "…ran on the opening prompt alone": pct(sum(1 for s in op if not s["later"]), len(op), 0),
        "…later prompts per session, mean": f"{sum(s['later'] for s in op) / len(op):.2f}" if op else "–",
        "…got a wrap-up prompt": pct(len(wr), len(op), 0),
        "…context at the first wrap-up prompt, median": k(med(cx)) if cx else "–",
        "…got a heated prompt": pct(sum(1 for s in op if s["heated"]), len(op), 0),
        "sessions with a question-tool call": pct(sum(1 for s in G if s["ask_tool"]), len(G), 0),
        "peak context, median": k(med([s["ctx_max"] for s in G if s["ctx_max"]])),
        "requests per session, median": med([s["turns"] for s in G]),
        "fresh tokens per session, median": k(med([s["fresh"] for s in G])),
        "fresh tokens per task closed": k(sum(s["fresh"] for s in closing) / sum(s["done"] for s in closing)) if closing else "–",
        "requests per task closed": f"{sum(s['turns'] for s in closing) / sum(s['done'] for s in closing):.0f}" if closing else "–",
        "tracker commands per task closed": f"{sum(s['calls'] for s in closing) / sum(s['done'] for s in closing):.1f}" if closing else "–",
        "tasks filed per task closed": f"{sum(s['adds'] for s in closing) / sum(s['done'] for s in closing):.2f}" if closing else "–",
        "`lint` runs per session": f"{verbs['lint'] / len(used):.1f}" if used else "–",
        "session-start tracker read, median bytes": med([s["onboard"] for s in G]),
        "injected digest, median bytes": med([s["prime_bytes"] for s in G if s["prime_bytes"]]) or "–",
        "busywork counted once, share of session content": pct(sum(s["busy"] for s in G), sum(s["total"] for s in G)),
        "busywork counted once, median tokens": k(med([s["busy"] // 4 for s in G])),
        "busywork compounded, share of what sessions re-submit": pct(sum(s["replay"] for s in G), sum(s["turned"] for s in G)),
        "busywork compounded, median tokens": k(med([s["replay"] for s in G])),
    }
    return m


def report():
    T = load()
    by = defaultdict(list)
    for s in T:
        by[s["line"]].append(s)
    lines = [ln for ln in ORDER if by.get(ln)]
    M = {ln: measures(by[ln]) for ln in lines}
    print(f"{len(T)} sessions of {len({s['label'] for s in T})} adopting repos; lines: " + ", ".join(f"{ln} {len(by[ln])}" for ln in lines))
    sections = (
        ("Corpus", ["sessions", "repos", "from → to", "the model most sessions ran", "sessions that ran a tracker command", "tracker commands",
                    "tracker commands per session, median", "tracker share of all tool calls"]),
        ("Mechanics", ["`--help` probes, share of commands", "commands ending in an error",
                       "verbs that do not exist, per 1,000 commands", "hand-edits of task files, share of store writes",
                       "shell reads of the store, per 100 sessions", "skill loaded, of sessions that used the tracker",
                       "sessions with a digest injected at start", "harness todo tool used beside the store, sessions",
                       "`start` per `close`", "`show --docs` per `start`", "sessions that wrote a handoff",
                       "sessions that piped a tracker command through `tail` or `head`"]),
        ("What the director typed", ["opener sessions", "…ran on the opening prompt alone", "…later prompts per session, mean",
                                     "…got a wrap-up prompt", "…context at the first wrap-up prompt, median",
                                     "…got a heated prompt", "sessions with a question-tool call"]),
        ("Throughput and tokens", ["sessions that closed a task", "tasks closed per session, median / p90", "peak context, median",
                                   "requests per session, median", "fresh tokens per session, median", "fresh tokens per task closed",
                                   "requests per task closed", "tracker commands per task closed", "tasks filed per task closed",
                                   "`lint` runs per session"]),
        ("Busywork", ["session-start tracker read, median bytes", "injected digest, median bytes",
                      "skill loads per session that loaded it, median", "skill text loaded per session, median bytes",
                      "busywork counted once, share of session content", "busywork counted once, median tokens",
                      "busywork compounded, share of what sessions re-submit", "busywork compounded, median tokens"]),
    )
    for title, names in sections:
        table(title, lines, [(n, [M[ln][n] for ln in lines]) for n in names])


def repos(min_n=8):
    """Per repo: the session before its store against its first line and its latest, where each has min_n sessions."""
    T = load()
    by = defaultdict(lambda: defaultdict(list))
    for s in T:
        by[s["label"]][s["line"]].append(s)
    names = ["sessions", "session-start tracker read, median bytes", "busywork counted once, share of session content",
             "busywork compounded, share of what sessions re-submit", "busywork compounded, median tokens",
             "requests per session, median", "…ran on the opening prompt alone", "…later prompts per session, mean",
             "tasks closed per session, median / p90", "fresh tokens per task closed", "requests per task closed"]
    for label in sorted(by):
        lines = [ln for ln in ORDER if len(by[label].get(ln, ())) >= min_n]
        if len(lines) < 2:
            continue
        M = {ln: measures(by[label][ln]) for ln in lines}
        table(label, lines, [(n, [M[ln][n] for ln in lines]) for n in names])


def models(min_n=20):
    T = load()
    names = ["sessions", "repos", "…ran on the opening prompt alone", "…later prompts per session, mean", "…got a wrap-up prompt",
             "tasks closed per session, median / p90", "requests per session, median", "fresh tokens per task closed",
             "requests per task closed", "tracker commands per task closed", "tasks filed per task closed", "`lint` runs per session",
             "busywork compounded, share of what sessions re-submit"]
    for ln in ORDER[-2:]:
        by = defaultdict(list)
        for s in T:
            if s["line"] == ln:
                by[s["model"]].append(s)
        cols = [m for m in sorted(by, key=lambda m: -len(by[m])) if len(by[m]) >= min_n]
        M = {m: measures(by[m]) for m in cols}
        table(f"{ln}, by model", cols, [(n, [M[m][n] for m in cols]) for n in names])


def pairs(min_n=8):
    T = load()
    a, b = ORDER[-2:]
    by = defaultdict(lambda: defaultdict(list))
    for s in T:
        by[s["label"]][s["line"]].append(s)
    names = ["sessions", "…ran on the opening prompt alone", "…later prompts per session, mean", "…got a wrap-up prompt",
             "tasks closed per session, median / p90", "requests per task closed", "tracker commands per task closed",
             "busywork compounded, share of what sessions re-submit"]
    rows = []
    for label in sorted(by):
        if len(by[label][a]) < min_n or len(by[label][b]) < min_n:
            continue
        A, B = measures(by[label][a]), measures(by[label][b])
        rows.append((label, [f"{A[n]} → {B[n]}" for n in names]))
    table(f"Each repo with {min_n} or more sessions on both lines, {a} → {b}", [n.lstrip("…") for n in names], rows)


def weight():
    """Flat busywork by the kind of record that carried it, and tracker output by verb, on the latest line."""
    line, latest = liner(), ORDER[-1]
    kinds, out, calls, n = Counter(), Counter(), Counter(), 0
    for r in c.sessions():
        if line(r) != latest:
            continue
        n += 1
        for busy, kind, _ in bw.analyze(r["path"]).samples:
            kinds[kind] += busy
        tool = {}
        for line_ in open(r["path"], encoding="utf-8", errors="replace"):
            try:
                rec = json.loads(line_)
            except Exception:
                continue
            if rec.get("type") not in ("user", "assistant") or rec.get("isSidechain"):
                continue
            for b in (rec.get("message") or {}).get("content") or []:
                if not isinstance(b, dict):
                    continue
                if b.get("type") == "tool_use" and b.get("name") == "Bash":
                    m = ms.MW_CMD.search((b.get("input") or {}).get("command", ""))
                    if m:
                        verb = "portfolio " + (m.group(2) or "?") if m.group(1) == "portfolio" else m.group(1)
                        tool[b.get("id")] = verb
                        calls[verb] += 1
                elif b.get("type") == "tool_result" and b.get("tool_use_id") in tool:
                    out[tool[b.get("tool_use_id")]] += sum(len(ch) for ch in bw.chunks(b.get("content")))
    total = sum(kinds.values())
    label = {"hook": "the digest injected at session start", "result": "output of tracker commands",
             "call": "tracker commands as typed", "text": "the agent's prose about the tracker",
             "thinking": "the agent's reasoning about the tracker", "user": "prompts and loaded skill text",
             "result-embed": "tracker lines inside other output", "call-embed": "tracker lines inside other commands",
             "attach": "other attachments", "system": "system records"}
    print(f"{n} sessions on {latest}; busywork counted once: {k(total // 4)} tokens, {k(total // 4 / n)} a session")
    table("Busywork by what carried it", ["share", "tokens per session"],
          [(label.get(kd, kd), [pct(v, total), k(v // 4 / n)]) for kd, v in kinds.most_common()])
    tot = sum(out.values())
    table("Output of tracker commands, by the first verb of the command", ["commands", "share of output", "bytes per command", "tokens per session"],
          [(f"`{v}`", [calls[v], pct(b_, tot), b_ // max(calls[v], 1), k(b_ // 4 / n)]) for v, b_ in out.most_common(14)])


def stores():
    """Tasks by the line their repo had pinned when they were filed: what each carries and how it ended."""
    import mine_rank
    m = c.meta()
    rows, stores_read = Counter(), set()
    for name, hist in m["pins"].items():
        if name == c.TOOL or name.startswith(c.TOOL + "-"):
            continue
        tasks = mine_rank.q(name, "SELECT gid, status, created, verify, waived, addressed_to, director_question FROM tasks")
        if tasks is None:
            continue
        edges = mine_rank.q(name, "SELECT src_gid, kind FROM edges") or []
        needs = {e["src_gid"] for e in edges if e["kind"] == "needs"}
        tree = {e["src_gid"] for e in edges if e["kind"] in ("parent", "discovered-from")}
        stores_read.add(name)
        for t in tasks:
            created, cur, at = (t["created"] or "")[:16], None, None
            for when, v in hist:
                if when <= created and (when != at or vkey(v) > vkey(cur)):
                    cur, at = v, when
            ln = "%d.%d" % vkey(cur)[:2] if cur else "pre"
            rows[ln, "tasks filed"] += 1
            rows[ln, "verify"] += bool(t["verify"])
            rows[ln, "needs"] += t["gid"] in needs
            rows[ln, "tree"] += t["gid"] in tree
            rows[ln, "ask"] += bool(t["addressed_to"])
            rows[ln, "done"] += t["status"] == "done"
            rows[ln, "dropped"] += t["status"] == "dropped"
            rows[ln, "waived"] += bool(t["waived"]) and t["status"] == "done"
    lines = [ln for ln in ORDER if rows[ln, "tasks filed"]]
    n = {ln: rows[ln, "tasks filed"] for ln in lines}
    print(f"{sum(n.values())} tasks in {len(stores_read)} stores")
    table("The stores, by the line a task was filed on", lines, [
        ("tasks filed", [n[ln] for ln in lines]),
        ("…carrying a `verify:`", [pct(rows[ln, "verify"], n[ln], 0) for ln in lines]),
        ("…with a dependency edge", [pct(rows[ln, "needs"], n[ln], 0) for ln in lines]),
        ("…under a parent or filed from another task", [pct(rows[ln, "tree"], n[ln], 0) for ln in lines]),
        ("…addressed to another repo", [pct(rows[ln, "ask"], n[ln], 1) for ln in lines]),
        ("…done by now", [pct(rows[ln, "done"], n[ln], 0) for ln in lines]),
        ("…dropped", [pct(rows[ln, "dropped"], n[ln], 0) for ln in lines]),
        ("…closed with a waiver, of done", [pct(rows[ln, "waived"], rows[ln, "done"], 1) for ln in lines]),
    ])


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    modes = {"build": build, "report": report, "repos": repos, "models": models, "pairs": pairs, "weight": weight, "stores": stores}
    if mode in modes:
        modes[mode]()
    else:
        sys.exit(__doc__.strip().split("\n\n")[1])
