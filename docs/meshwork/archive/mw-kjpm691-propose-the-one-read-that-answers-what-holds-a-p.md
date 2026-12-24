---
id: mw-kjpm691
title: "Propose the one read that answers what holds a program up — a scope across stores, its ready blockers ranked by what waits on them"
parent: mw-nybkmst
category: core/graph
verify: exists docs/pending/PROPOSAL-program-read.md
seq: 58
docs:
  - docs/pending/README.md
status: done
created: 2026-12-24T01:31Z
---
Part 3, widened by the ask's second comment: the one read is a program's status. From given
roots and labels, a scope that follows `needs` across stores and takes in the parents of what
it reaches; then size per store by status, milestones (children done of total, close date),
ready blockers ranked by union `unlock` with their claims, the chain from a stalled milestone
to its ready root, each milestone's open needs in other stores, and the asks by answer state.
The comment lists nine such tables and the queries that produced them by hand.

The CLI surface is frozen, so the shape is the director's: a verb, a scope flag on
`portfolio ready` or `portfolio stats`, views in the union, or a recipe in the skill. This
task writes the proposal for that ruling in `docs/pending/`, with each option's holes, what
each costs in bytes per call, and a recommendation; `docs/pending/README.md` gains its line.
It builds nothing. The build is filed from the ruling.

Known going in: `--under` stops at a store's own children, and shallan's lap tasks are roots
in their own store linked to the portfolio only by `needs`; `portfolio ready` prunes
`sequence.md`, so a read that must change nothing cannot ride on it; DataFusion refuses a
scalar subquery, which cost the hand-written version a CROSS JOIN.

## log
- 2026-12-24T01:31Z created
- 2026-12-24T14:16Z open→doing — claimed by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T14:32Z doing→done — verify exit 0 @ c97ffc8+1

## comments
- 2026-12-24T14:32Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] What the measuring changed. The recipe is not ruled out by the engine: the 12-14 query's walk blew up because it recursed with UNION ALL (27,033 rows for 140 tasks at depth 10); with UNION the same scope comes back in one pass, so option A is real and costs 2,848 bytes of SQL per ask. The ask's claim that following needs and taking parents would find both umbrellas with no hand-picked seed does not hold on 2026-12-24: one of them is joined to the program only by relates and by needs on closed tasks, and only the widest rule takes it in, with twice the tasks. And the root alone reaches 71 of the 137 live tasks the program's labels give, so the seeds are roots and labels both.
