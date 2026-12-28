---
id: mw-60rm0vb
title: Give the director's standing rules a place the store repeats — a short director-written list prime prints in its footer
status: open
category: product/prime
verify: run cargo test e2e::prime_prints_standing_rules
docs:
  - docs/archive/CASE-STUDY-sessions-on-0.5.md#63-give-the-owners-words-a-place-in-the-store-flag
  - docs/archive/CASE-STUDY-sessions-on-0.5.md#38-where-the-lesson-goes
created: 2026-12-02T19:36Z
---

Backlog, unprioritized, and out of the next release. The owner, 2026-12-02, asked which of the
case study's unruled items to build: "add a task to the backlog for standing rules but it's not
prioritized or in scope for this next release". This is the case study's item 18. Items 16, 17a
and 17b were offered in the same question and not picked.

The finding (§3.8): rules the owner gives about the tracker — one answered ask at a time, an
owner gate is asked rather than written, filing an ask means pause — live nowhere the tracker can
repeat them. The agent's correction went to a memory file 47 times in 152 incidents, and a memory
file is invisible to `prime`, to siblings, to `lint` and to the owner.

The shape the case study proposed: a short owner-authored `[rules]` list that `prime` prints in
its footer beside the session rules it already carries, under a cap, because it spends `prime`'s
byte budget.

Open, and the owner's: where the list lives. The case study put it in each repo's
`config.toml`; on 2026-09-20 the owner rejected bands partly because "making people set up
another repo specific config file sucks and i hate it". A list shared through the portfolio
registry, beside `repos.toml`, is the other place.

## log
- 2026-12-02T19:36Z created
