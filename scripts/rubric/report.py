#!/usr/bin/env python3
"""The tables of docs/pending/SPIKE-prioritization-rubric.md Appendix A.1, from a spans.py output.
Read-only.

    python3 -I scripts/rubric/report.py <spans.json>
"""
import json
import statistics
import sys
from collections import Counter, defaultdict
from datetime import datetime


def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else None


def dist(name, xs, unit="h"):
    if not xs:
        return f"| {name} | 0 | | | | |"
    return (f"| {name} | {len(xs)} | {statistics.median(xs):.2f}{unit} | {q(xs, .75):.2f}{unit} | "
            f"{q(xs, .9):.2f}{unit} | {sum(1 for x in xs if unit == 'h' and x < .25) if unit == 'h' else '—'} |")


def overlap(rows, start_field):
    """(hours of each interval covered by another interval of the same session, total hours).
    An interval runs from `start_field` (falling back to `doing`) to `done`."""
    by_session = defaultdict(list)
    for r in rows:
        a = datetime.fromisoformat(r.get(start_field) or r["doing"])
        by_session[r["session"]].append((a, datetime.fromisoformat(r["done"])))
    covered = total = 0.0
    n_any = n = 0
    for spans in by_session.values():
        for i, (a, b) in enumerate(spans):
            total += (b - a).total_seconds() / 3600
            others = sorted((max(a, c), min(b, d)) for j, (c, d) in enumerate(spans) if j != i and c < b and d > a)
            n += 1
            n_any += bool(others)
            cur_a = cur_b = None
            for c, d in others:                     # union of the overlapping pieces
                if cur_b is None or c > cur_b:
                    if cur_b is not None:
                        covered += (cur_b - cur_a).total_seconds() / 3600
                    cur_a, cur_b = c, d
                else:
                    cur_b = max(cur_b, d)
            if cur_b is not None:
                covered += (cur_b - cur_a).total_seconds() / 3600
    return covered, total, n_any, n


def main():
    d = json.load(open(sys.argv[1]))
    print("rule:", d["stats"]["rule"], "| sessions:", d["stats"]["sessions"],
          "| with a transition:", d["stats"]["sessions_with_a_transition"])
    rows = d["rows"]
    started = [r for r in rows if r["kind"] == "started"]
    closed = [r for r in started if r.get("done")]
    print(f"\nstarted in a session: {len(started)} | closed in the same session: {len(closed)}")
    by = Counter(r["start_by"] for r in closed)
    print("span starts at:", dict(by))
    print("  a batch event (one read or filing naming several tasks):", sum(1 for r in closed if r["batch_start"]))
    print("  crosses another task's start or close:", sum(1 for r in closed if r["other_transition"]))
    broken = [r for r in closed if r["start_by"] == "doing" and r["interim"]]
    print("  start at →doing because another task was read or filed in between:", len(broken))
    print("\n| span | n | median | p75 | p90 | under 15 min |\n|---|---:|---:|---:|---:|---:|")
    print(dist("`doing` → done", [r["doing_h"] for r in closed]))
    print(dist("start → done (the rule)", [r["span_h"] for r in closed]))
    for how in ("read", "filed", "prime"):
        sub = [r for r in closed if r["start_by"] == how]
        if sub:
            print(dist(f"{how} → `doing`, spans started by a {how}", [r["before_doing_h"] for r in sub]))
    pre = [r for r in closed if r["start_by"] != "doing" and r["span_h"] > 0]
    shares = [r["before_doing_h"] / r["span_h"] for r in pre]
    if shares:
        print(f"\nshare of the span before `doing`, where the span starts earlier: median {statistics.median(shares):.2f},"
              f" p90 {q(shares, .9):.2f} (n={len(shares)})")
    print(f"tokens in the span: median {statistics.median([r['tokens'] for r in closed]) / 1000:.0f}k,"
          f" p90 {q([r['tokens'] for r in closed], .9) / 1000:.0f}k")
    for label, field in (("span", "start"), ("`doing`", "doing")):
        cov, tot, n_any, n = overlap(closed, field)
        print(f"{label} intervals overlapping another in the same session: {n_any} of {n} tasks; "
              f"{cov:.1f} of {tot:.1f} hours ({cov / tot:.0%})")
    long = [r for r in closed if r["span_h"] >= 8]
    print(f"spans of 8 h or more: {len(long)}, holding {sum(r['span_h'] for r in long):.1f} of "
          f"{sum(r['span_h'] for r in closed):.1f} span hours")
    ns = [r for r in rows if r["kind"] == "never_started"]
    print(f"\nclosed with no →doing in the session: {len(ns)}; with a read or filing reached: "
          f"{sum(1 for r in ns if r.get('start'))}")


if __name__ == "__main__":
    main()
