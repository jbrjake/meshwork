#!/usr/bin/env python3
"""Where `docs:` links land relative to anchored clauses, and which of them their task pins.

    python3 -I scripts/pins/links.py

Read-only over every store beside this checkout. A link is classified by the heading its fragment
names under the two slug rules of `src/docs.rs`:
  on a clause        the heading carries `{#sp-…}`
  inside a clause    the heading sits under an anchored heading
  holds clauses      the heading is not anchored and anchored headings sit under it
  outside            the document carries anchors and this section touches none
Prints counts only, stores as letters.
"""
import collections
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402


def classify(heads, frag, pinned):
    if frag is None:
        return "whole-file link"
    if frag.startswith("sp-"):
        return "fragment spelled as a clause id"
    i = c.find_heading(heads, frag)
    if i is None:
        return "fragment names no heading"
    level, _, anchor = heads[i]
    if anchor:
        return "on a clause, pinned by its task" if anchor in pinned else "on a clause, not pinned"
    walk = level
    for j in range(i - 1, -1, -1):
        if heads[j][0] < walk:
            if heads[j][2]:
                return "inside a clause"
            walk = heads[j][0]
    for j in range(i + 1, len(heads)):
        if heads[j][0] <= level:
            break
        if heads[j][2]:
            return "holds clauses"
    return "outside any clause"


def main():
    labels = c.stores()
    tot = collections.Counter()
    land, land_live = collections.Counter(), collections.Counter()
    per = {}
    anchored_docs = set()
    hot = collections.Counter()
    for repo, label in labels:
        s = per[label] = collections.Counter()
        for fm, _ in c.documents(repo / "docs" / "meshwork"):
            live = bool(c.LIVE.search(fm))
            refs, links = c.pins(fm), c.items(fm, "docs")
            s["tasks"] += 1
            s["live"] += live
            s["tasks with docs"] += bool(links)
            s["docs links"] += len(links)
            s["tasks with pins"] += bool(refs)
            s["live tasks with pins"] += bool(refs) and live
            s["pins"] += len(refs)
            linked = {c.split_link(repo, l)[:2] for l in links}
            s["pins whose task links the document"] += sum(
                c.split_link(repo, r.rsplit("#", 1)[0])[:2] in linked for r in refs)
            pinned = {r.rsplit("#", 1)[1] for r in refs}
            for link in links:
                base, path, frag = c.split_link(repo, link)
                heads = c.headings_of(base, path)
                if not heads or not any(a for _, _, a in heads):
                    if heads and frag and live and (i := c.find_heading(heads, frag)) is not None:
                        hot[(str(base), path, i)] += 1
                    continue
                anchored_docs.add((str(base), path))
                kind = classify(heads, frag, pinned)
                land[kind] += 1
                land_live[kind] += live
                if live and kind in ("outside any clause", "holds clauses"):
                    hot[(str(base), path, c.find_heading(heads, frag))] += 1
        tot.update(s)

    print(f"stores {len(labels)}, of which carry a pin {sum(1 for s in per.values() if s['pins'])}")
    for k in ("tasks", "live", "tasks with docs", "docs links", "tasks with pins", "live tasks with pins",
              "pins", "pins whose task links the document"):
        print(f"  {k:38} {tot[k]:>6}")
    print(f"  {'documents carrying a clause anchor':38} {len(anchored_docs):>6}")

    print(f"\n{'docs links into anchored documents':38} {'all':>6} {'live':>6}")
    for k, n in land.most_common():
        print(f"  {k:36} {n:>6} {land_live[k]:>6}")
    print(f"  {'total':36} {sum(land.values()):>6} {sum(land_live.values()):>6}")

    print("\nsections with no anchor, by live tasks linking them")
    for floor in (2, 3, 5, 10):
        print(f"  linked by {floor:>2} or more live tasks  {sum(1 for n in hot.values() if n >= floor):>5}")

    print(f"\n{'store':10} {'tasks':>6} {'live':>5} {'pins':>5} {'live tasks with pins':>21}")
    for _, label in labels:
        s = per[label]
        if s["pins"]:
            print(f"{label:10} {s['tasks']:>6} {s['live']:>5} {s['pins']:>5} {s['live tasks with pins']:>21}")


if __name__ == "__main__":
    main()
