#!/usr/bin/env python3
"""How large a program's scope is under each rule for reaching it from its roots.

    python3 -I scripts/program/reach.py <repo#id | label:<label>>...

Read-only over the portfolio union. Every rule takes the roots and everything under them by
`parent`; they differ in which `needs` they follow and what they take in beside the task a
need reached. Prints counts only, stores as letters.
"""
import collections
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

RULES = [
    ("1  under the roots by parent", dict(needs=None)),
    ("2  and what a member needs, while it is live", dict(needs="live")),
    ("3  and what a member needs, closed or not", dict(needs="any")),
    ("4  rule 2 and the parents of what a need reached", dict(needs="live", parents=True)),
    ("5  rule 4 and everything under those parents", dict(needs="live", parents=True, siblings=True)),
    ("6  rule 5 over needs closed or not", dict(needs="any", parents=True, siblings=True)),
]


def main():
    union = c.Union()
    roots, seeded = c.seeds_from_argv(union)
    scopes = [(name, union.reach(roots, **rule)) for name, rule in RULES]
    names = c.Names(union, scopes[-1][1])
    stores = len({t["repo"] for t in union.tasks.values()})
    print(f"{seeded}; the union holds {len(union.tasks)} tasks in {stores} stores")
    print(f"{'rule':50s} {'tasks':>5s} {'live':>5s} {'ready':>5s}  by store")
    for name, scope in scopes:
        stores = collections.Counter(union.tasks[g]["repo"] for g in scope)
        live = sum(1 for g in scope if union.live(g))
        ready = sum(1 for g in scope if union.ready_leaf(g))
        by = " ".join(f"{names.store(repo)} {n}" for repo, n in stores.most_common())
        print(f"{name:50s} {len(scope):5d} {live:5d} {ready:5d}  {by}")
    base = scopes[1][1]
    wider = scopes[4][1] - base
    live = sum(1 for g in wider if union.live(g))
    print(f"\nrule 5 adds {len(wider)} tasks to rule 2, {live} of them live; no member of rule 2 needs one of those")


main()
