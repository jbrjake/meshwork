#!/usr/bin/env python3
"""What sessions on the target release did with what the release added. Read-only.

    python3 -I scripts/survey/features.py build      # scan the target release's sessions -> $SURVEY_WORK/features.json
    python3 -I scripts/survey/features.py report     # uptake of each surface, each hint line and what followed it
    python3 -I scripts/survey/features.py questions  # the questions prime held for the director: how often shown, how answered
    python3 -I scripts/survey/features.py batches N  # -> $SURVEY_WORK/batches/hints-NN.txt, the sessions richest in hints

A *surface* is a flag, sub-verb or view a session typed (USES). A *hint* is a line the tracker
printed at a transition (common.HINTS). For the hints a follow-through can be read off the next
calls, the report counts it: after `start` names linked documents, whether `show --docs` or a
Read of a linked path came before the next `start` or `close`; after `add --from` asks whether
the new task is a step, whether a `reopen`, `drop` or `close` of either task came next.
"""
import json
import os
import re
import sys
from collections import Counter, defaultdict

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402
sys.path.insert(1, c.SCRIPTS)
import mine_sessions as ms  # noqa: E402  (regexes only)

MW = r"meshwork\s+(?:--\S+\s+)*"
USES = [(k, re.compile(v)) for k, v in (
    ("block --director", MW + r"block\s[^|;&\n]*--director\b"),
    ("reopen --answer", MW + r"reopen\s[^|;&\n]*--answer\b"),
    ("ready scoped", MW + r"ready\s[^|;&\n]*--(?:cat|label|under|for)\b"),
    ("prime scoped", MW + r"prime\s[^|;&\n]*--(?:cat|label|under|for)\b"),
    ("prime re-run", MW + r"prime\b"),
    ("lint --session", MW + r"lint\s[^|;&\n]*--session\b"),
    ("lint <id>", MW + r"lint\s+(?:--fix\s+)?[a-z]{2,3}-[a-z0-9]{4,7}\b"),
    ("lint --fix", MW + r"lint\s[^|;&\n]*--fix\b"),
    ("lint --explain", MW + r"lint\s[^|;&\n]*--explain\b"),
    ("show --docs", MW + r"show\s[^|;&\n]*--docs\b"),
    ("show <repo>#<id>", MW + r"show\s+[\w.-]+#[a-z]{2,3}-[a-z0-9]{4,7}\b"),
    ("set --label/--unlabel", MW + r"set\s[^|;&\n]*--(?:un)?label\b"),
    ("add --batch", MW + r"add\s[^|;&\n]*--batch\b"),
    ("add --from", MW + r"add\s[^|;&\n]*--from\b"),
    ("add --to", MW + r"add\s[^|;&\n]*--to\b"),
    ("add --dry-run", MW + r"add\s[^|;&\n]*--dry-run\b"),
    ("verify: children done", r"children done"),
    ("dep add (no --needs)", MW + r"dep\s+add\s+\S+\s+[a-z]{2,3}-[a-z0-9]{4,7}\b"),
    ("close --waive", MW + r"close\s[^|;&\n]*--waive\b"),
    ("close --approve", MW + r"close\s[^|;&\n]*--approve\b"),
    ("asks", MW + r"asks\b"),
    ("why", MW + r"why\b"),
    ("q upstream", MW + r"(?:portfolio\s+)?q\s[^\n]*\bupstream\b"),
    ("q director_question", MW + r"(?:portfolio\s+)?q\s[^\n]*\bdirector_question\b"),
    ("AskUserQuestion", r"^$"),                       # counted from the tool name, never from a command
)]
HINTS = [(k, re.compile(v)) for k, v in c.HINTS]
START = re.compile(MW + r"start\s+([a-z]{2,3}-[a-z0-9]{4,7})\b")
NEXT_TASK = re.compile(MW + r"(?:start|close)\s")
SHOW_DOCS = re.compile(MW + r"show\s[^|;&\n]*--docs\b")
UNDO = re.compile(MW + r"(?:reopen|drop|close)\s")
Q_LINE = re.compile(r"^- (\S+) \[(\d+)d\] ", re.M)
ANSWER = re.compile(MW + r"reopen\s+([a-z]{2,3}-[a-z0-9]{4,7})\s[^|;&\n]*--answer\b")
HOLD = re.compile(MW + r"block\s+([a-z]{2,3}-[a-z0-9]{4,7})\s[^|;&\n]*--director\b")


def scan(r):
    s = {"session": r["session"], "label": r["label"], "start": r["start"], "opener": r["opener"],
         "n_prompts": r["n_prompts"], "uses": Counter(), "hints": Counter(), "calls": 0,
         "docs_hint": 0, "docs_read": 0, "step_asked": 0, "step_undone": 0, "prime_questions": 0, "asked_after_questions": 0,
         "q_shown": [], "q_answered": [], "q_held": [], "done": 0}
    tool = {}                                   # tool_use id -> command
    pending_docs = pending_step = None          # calls left before the hint's follow-through window closes
    questions_open = False
    for line in open(r["path"], encoding="utf-8", errors="replace"):
        try:
            rec = json.loads(line)
        except Exception:
            continue
        typ = rec.get("type")
        if typ == "attachment":
            body = json.dumps(rec.get("attachment") or {})
            if "questions to put to the director" in body:
                if not s["prime_questions"]:
                    text = (rec.get("attachment") or {}).get("content") or ""
                    block = text.split("questions to put to the director", 1)[1].split("\nnext ", 1)[0] if isinstance(text, str) else ""
                    s["q_shown"] = [[i, int(d)] for i, d in Q_LINE.findall(block)]
                s["prime_questions"] += 1
                s["hints"]["director-questions"] += 1
                questions_open = True
            for k, rx in HINTS:
                if k != "director-questions" and rx.search(body):
                    s["hints"][k] += 1
            continue
        if typ not in ("user", "assistant") or rec.get("isSidechain"):
            continue
        content = (rec.get("message") or {}).get("content")
        if typ == "user":
            if isinstance(content, list):
                for b in content:
                    if isinstance(b, dict) and b.get("type") == "tool_result" and b.get("tool_use_id") in tool:
                        body = ms.result_text(b.get("content"))
                        ran_close = any(m.group(1) == "close" for m in ms.MW_CMD.finditer(tool[b.get("tool_use_id")]))
                        s["done"] = c.closes(ran_close, body, s["done"])
                        for k, rx in HINTS:
                            n = len(rx.findall(body))
                            if n:
                                s["hints"][k] += n
                                if k == "start-docs":
                                    s["docs_hint"] += 1
                                    pending_docs = True
                                elif k == "add-from-step":
                                    s["step_asked"] += 1
                                    pending_step = 6
            continue
        for b in content or []:
            if not (isinstance(b, dict) and b.get("type") == "tool_use"):
                continue
            name, inp = b.get("name", ""), b.get("input") or {}
            if name == "AskUserQuestion":
                s["uses"]["AskUserQuestion"] += 1
                if questions_open:
                    s["asked_after_questions"] += 1
                    questions_open = False
            if name == "Read" and pending_docs and not ms.STORE_PATH.search(inp.get("file_path", "")) \
                    and re.search(r"\.(?:md|txt|rst)$", inp.get("file_path", "")):
                s["docs_read"] += 1
                pending_docs = None
            if name != "Bash":
                continue
            cmd = inp.get("command", "")
            if "meshwork" not in cmd:
                continue
            tool[b.get("id")] = cmd
            s["calls"] += 1
            s["q_answered"] += ANSWER.findall(cmd)
            s["q_held"] += HOLD.findall(cmd)
            for k, rx in USES:
                if rx.search(cmd):
                    s["uses"][k] += 1
            if pending_docs:
                if SHOW_DOCS.search(cmd):
                    s["docs_read"] += 1
                    pending_docs = None
                elif NEXT_TASK.search(cmd):
                    pending_docs = None
            if pending_step:
                if UNDO.search(cmd):
                    s["step_undone"] += 1
                    pending_step = None
                else:
                    pending_step -= 1
    s["uses"], s["hints"] = dict(s["uses"]), dict(s["hints"])
    return s


def load():
    return json.load(open(os.path.join(c.work(), "features.json")))


def report():
    F = load()
    used = [s for s in F if s["calls"]]
    print(f"target release line: {c.meta()['era']} — {len(F)} sessions, {len(used)} with a tracker call, "
          f"{sum(s['calls'] for s in F)} tracker commands")
    print("\nsurface: sessions (share of sessions with a tracker call) / uses")
    tot, ses = Counter(), Counter()
    for s in F:
        for k, n in s["uses"].items():
            tot[k] += n
            ses[k] += 1
    for k, _ in USES:
        print(f"  {k:26s} {ses[k]:4d} ({100 * ses[k] / max(len(used), 1):5.1f}%)  {tot[k]:5d}")
    print("\nhint line: sessions / times printed")
    tot, ses = Counter(), Counter()
    for s in F:
        for k, n in s["hints"].items():
            tot[k] += n
            ses[k] += 1
    for k, _ in HINTS:
        print(f"  {k:20s} {ses[k]:4d} ({100 * ses[k] / max(len(used), 1):5.1f}%)  {tot[k]:5d}")
    dh, dr = sum(s["docs_hint"] for s in F), sum(s["docs_read"] for s in F)
    print(f"\nstart named linked documents {dh} times; `show --docs` or a Read of a document followed before the next "
          f"start or close {dr} times ({100 * dr / max(dh, 1):.0f}%)")
    sa, su = sum(s["step_asked"] for s in F), sum(s["step_undone"] for s in F)
    print(f"add --from asked whether the task is a step {sa} times; a reopen, drop or close came within six tracker "
          f"commands {su} times ({100 * su / max(sa, 1):.0f}%)")
    pq = [s for s in F if s["prime_questions"]]
    print(f"prime led with questions for the director in {len(pq)} sessions; an AskUserQuestion call followed in "
          f"{sum(1 for s in pq if s['asked_after_questions'])}; `reopen --answer` ran in {sum(1 for s in pq if s['uses'].get('reopen --answer'))}")
    by = defaultdict(lambda: [0, 0])
    for s in used:
        by[s["label"]][0] += 1
        by[s["label"]][1] += bool(s["uses"].get("show --docs"))
    print("show --docs by repo (sessions using it / sessions):", {k: f"{v[1]}/{v[0]}" for k, v in sorted(by.items())})


def questions():
    F = sorted(load(), key=lambda s: s["start"])
    led = [s for s in F if s["q_shown"]]
    print(f"sessions whose digest led with a question for the director: {len(led)} of {len(F)} ({100 * len(led) / len(F):.0f}%)")
    n = sorted(len(s["q_shown"]) for s in led)
    print(f"  questions shown per such session: median {n[len(n) // 2]}, max {n[-1]}")
    solo = [s for s in led if s["n_prompts"] == 1]
    d = sorted(s["done"] for s in solo)
    print(f"  …in which the director typed nothing after the opening prompt: {len(solo)}; tasks those closed: median {d[len(d) // 2] if d else 0}")
    print(f"  …with a question-tool call: {sum(1 for s in led if s['uses'].get('AskUserQuestion'))}; "
          f"with `reopen --answer`: {sum(1 for s in led if s['q_answered'])}")
    shown, age, answered, held = Counter(), {}, set(), set()
    for s in F:
        for i, days in s["q_shown"]:
            shown[s["label"], i] += 1
            age[s["label"], i] = max(days, age.get((s["label"], i), 0))
        answered |= {(s["label"], i) for i in s["q_answered"]}
        held |= {(s["label"], i) for i in s["q_held"]}
    k = sorted(shown.values())
    print(f"distinct questions shown: {len(shown)} in {len({r for r, _ in shown})} repos; sessions each led: median {k[len(k) // 2]}, "
          f"p90 {k[min(len(k) - 1, int(.9 * len(k)))]}, max {k[-1]}; shown in 5 or more sessions: {sum(1 for x in k if x >= 5)}")
    a = sorted(age.values())
    print(f"  oldest age a question was shown at: median {a[len(a) // 2]}d, max {a[-1]}d; shown at 7d or older: {sum(1 for x in a if x >= 7)}")
    print(f"  answered with `reopen --answer` in a session of this corpus: {len(set(shown) & answered)} of {len(shown)}")
    print(f"questions held with `block --director` in this corpus: {len(held)}; answers recorded with `reopen --answer`: {len(answered)}; "
          f"held and answered in the same session: {sum(1 for s in F for i in s['q_held'] if i in s['q_answered'])}")
    never = [x for x in shown if x not in answered]
    print(f"  shown and not answered in the corpus: {len(never)}; the sessions those led: {sum(shown[x] for x in never)}")
    by = Counter(r for r, _ in shown)
    print("  questions by repo:", dict(by.most_common()))


def batches(n):
    F = [s for s in load() if s["hints"]]
    for s in F:
        rare = sum(1 for k in s["hints"] if k not in ("session-count", "start-docs", "context-rule"))
        s["rich"] = 3 * rare + len(s["hints"]) + min(s["step_asked"], 3)
    F.sort(key=lambda s: -s["rich"])
    picked, per = [], Counter()
    for s in F:
        if per[s["label"]] < 2 * n + 2 and len(picked) < 12 * n:
            picked.append(s)
            per[s["label"]] += 1
    out = os.path.join(c.work(), "batches")
    os.makedirs(out, exist_ok=True)
    picked.sort(key=lambda s: (s["label"], s["start"]))
    for i in range(n):
        with open(os.path.join(out, f"hints-{i + 1:02d}.txt"), "w") as f:
            for s in picked[i::n]:
                kinds = ",".join(f"{k}×{v}" for k, v in sorted(s["hints"].items()) if k not in ("session-count", "context-rule"))
                f.write(f"{s['session'][:8]}  {s['label']:9s} {s['start'][:10]} hints: {kinds}\n")
    print("sessions with a hint:", len(F), " picked:", len(picked), dict(per))


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "build":
        out = [scan(r) for r in c.sessions() if r["era"] in c.NEW]
        json.dump(out, open(os.path.join(c.work(), "features.json"), "w"))
        print("scanned", len(out))
    elif mode == "report":
        report()
    elif mode == "questions":
        questions()
    elif mode == "batches":
        batches(int(sys.argv[2]))
    else:
        sys.exit(__doc__.strip().split("\n\n")[1])
