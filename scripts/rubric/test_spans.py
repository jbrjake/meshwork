#!/usr/bin/env python3
"""Checks for spans.py — the walk-back rule, the interim list, and the transcript parser on a
small fixture. Read-only; the fixture lives in a temporary directory.

    python3 -I scripts/rubric/test_spans.py            # exit 0 iff every check passes
    python3 -I scripts/rubric/test_spans.py --mutate   # the same checks against copies of spans.py
                                                       # with one rule broken each; every copy must fail
"""
import json
import os
import shutil
import sys
import tempfile
import types
from datetime import datetime, timedelta

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True                  # no __pycache__ beside the scripts
sys.path.insert(0, HERE)
import common as C  # noqa: E402

SRC = open(os.path.join(HERE, "spans.py"), encoding="utf-8").read()
P = C.aliases()[0]
A, B, X = f"{P}-aaaa111", f"{P}-bbbb222", f"{P}-xxxx333"
MUTATIONS = {
    "another task's read no longer ends the walk":
        ("        if linked is not None and all(linked(tid, o) for o in p):\n            continue\n        break",
         "        if linked is not None and all(linked(tid, o) for o in p):\n            continue\n        continue"),
    "the earliest read no longer wins": ("        if tid in p:\n            start = j\n            continue",
                                         "        if tid in p:\n            start = j\n            break"),
    "a filing is no longer a read": ('SETS = ("read", "filed", "prime")', 'SETS = ("read", "prime")'),
    "show headers are not parsed": ("shown = frozenset(SHOW_HEAD.findall(out))", "shown = frozenset()"),
    "clip takes the first transition, not the last": (
        "    return max((j for j in range(start, k) if events[j][1] in",
        "    return min((j for j in range(start, k) if events[j][1] in"),
}


def load(src):
    m = types.ModuleType("spans")
    m.__file__ = os.path.join(HERE, "spans.py")
    exec(compile(src, "spans.py", "exec"), m.__dict__)
    return m


T0 = datetime(2026, 12, 1, 12, 0)


def ev(*xs):
    return [(T0 + timedelta(minutes=i), k, v) for i, (k, v) in enumerate(xs)]


def S(*ids):
    return frozenset(ids)


def walk_checks(S_):
    W = S_.walk_back
    cases = [
        ("one read then start", ev(("read", S(A)), ("doing", A)), {}, 0),
        ("two reads, the earliest wins", ev(("read", S(A)), ("read", S(A)), ("doing", A)), {}, 0),
        ("another task read in between -> start", ev(("read", S(A)), ("read", S(B)), ("doing", A)), {}, None),
        ("a read of B before A's run bounds it", ev(("read", S(B)), ("read", S(A)), ("doing", A)), {}, 1),
        ("another task's close does not end the walk", ev(("read", S(A)), ("done", B), ("doing", A)), {}, 0),
        ("... unless --stop-at-transitions", ev(("read", S(A)), ("done", B), ("doing", A)),
         {"stop_transitions": True}, None),
        ("a filing is a read", ev(("filed", S(A)), ("doing", A)), {}, 0),
        ("a batch filing naming A counts for A", ev(("filed", S(A, B)), ("doing", A)), {}, 0),
        ("filing B after A's read breaks A's run", ev(("read", S(A)), ("filed", S(B)), ("doing", A)), {}, None),
        ("no read -> start", ev(("done", B), ("doing", A)), {}, None),
        ("the digest is ignored without --prime", ev(("prime", S(A)), ("doing", A)), {}, None),
        ("the digest counts with --prime", ev(("prime", S(A)), ("read", S(A)), ("doing", A)), {"prime": True}, 0),
        ("a linked read is skipped with --linked", ev(("read", S(A)), ("read", S(B)), ("doing", A)),
         {"linked": lambda a, b: b == B}, 0),
        ("an unlinked read still breaks with --linked", ev(("read", S(A)), ("read", S(X)), ("doing", A)),
         {"linked": lambda a, b: b == B}, None),
    ]
    fails = []
    for name, events, kw, want in cases:
        got = W(events, len(events) - 1, A, **kw)
        if got != want:
            fails.append(f"{name}: got {got}, want {want}")
    got = S_.clip(ev(("read", S(A)), ("doing", B), ("done", B), ("doing", A)), 0, 3, A)
    if got != 2:
        fails.append(f"clip finds the last other transition: got {got}, want 2")
    got = S_.clip(ev(("read", S(A)), ("read", S(A)), ("doing", A)), 0, 2, A)
    if got is not None:
        fails.append(f"clip with no other transition: got {got}, want None")
    got = S_.interim(ev(("read", S(A)), ("read", S(B)), ("filed", S(X)), ("doing", A)), 3, A)
    if got != sorted([B, X]):
        fails.append(f"interim lists the reads after A's last read: got {got}")
    return fails


def parser_checks(S_):
    d = tempfile.mkdtemp(prefix="spans-fixture-")
    try:
        os.makedirs(os.path.join(d, "proj"))
        stamp = lambda m: (T0 + timedelta(minutes=m)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
        recs = [
            {"type": "attachment", "uuid": "u0", "timestamp": stamp(0),
             "attachment": {"hookEvent": "SessionStart", "content": f"store — 3 open\nnext → {A} Do it"}},
            {"type": "user", "uuid": "u1", "timestamp": stamp(1), "message": {"content": [
                {"type": "tool_result", "tool_use_id": "x", "content": f"{A} — Do it [open]\ncategory: a/b"}]}},
            {"type": "assistant", "uuid": "u2", "timestamp": stamp(2), "message": {
                "id": "m1", "usage": {"input_tokens": 10, "cache_creation_input_tokens": 5, "output_tokens": 7},
                "content": [{"type": "tool_use", "name": "Read", "id": "r1",
                             "input": {"file_path": f"/x/docs/meshwork/{B}-something.md"}}]}},
            {"type": "user", "uuid": "u3", "timestamp": stamp(3), "message": {"content": [
                {"type": "tool_result", "tool_use_id": "y", "content": f"{X}\n  docs/meshwork/{X}-new.md\n"}]}},
            {"type": "user", "uuid": "u4", "timestamp": stamp(4), "message": {"content": [
                {"type": "tool_result", "tool_use_id": "z", "content": f"{A} open→doing\n{B} doing→done (verify exit 0)"}]}},
        ]
        path = os.path.join(d, "proj", "fixture.jsonl")
        with open(path, "w") as f:
            for r in recs:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        events, usage = S_.session_events(path, set())
        got = [(e[1], e[2] if isinstance(e[2], str) else sorted(e[2])) for e in events]
        want = [("prime", [A]), ("read", [A]), ("read", [B]), ("filed", [X]), ("doing", A), ("done", B)]
        fails = [] if got == want else [f"parser: got {got}, want {want}"]
        if usage != [(T0 + timedelta(minutes=2), 22)] and [u[1] for u in usage] != [22]:
            fails.append(f"usage: got {usage}")
        again, _ = S_.session_events(path, {"u1"})
        if any(e[1] == "read" and A in e[2] for e in again):
            fails.append("a record uuid already seen is counted again")
        return fails
    finally:
        shutil.rmtree(d)


def run(src):
    S_ = load(src)
    return walk_checks(S_) + parser_checks(S_)


def main():
    if "--mutate" not in sys.argv:
        fails = run(SRC)
        for f in fails:
            print("FAIL", f)
        print("ok" if not fails else f"{len(fails)} failure(s)")
        return 1 if fails else 0
    caught = 0
    for name, (old, new) in MUTATIONS.items():
        if SRC.count(old) != 1:
            print(f"cannot apply mutation '{name}': pattern found {SRC.count(old)} times")
            return 2
        fails = run(SRC.replace(old, new))
        caught += bool(fails)
        print(("caught " if fails else "MISSED ") + name + (f" — {fails[0]}" if fails else ""))
    print(f"{caught} of {len(MUTATIONS)} mutations caught")
    return 0 if caught == len(MUTATIONS) else 1


if __name__ == "__main__":
    sys.exit(main())
