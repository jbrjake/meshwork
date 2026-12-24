---
id: mw-20317vg
title: Take unlock and needed-by from the union in why and prime's graph line where a registry is present — or say the count is this store's alone
parent: mw-nybkmst
needs: [mw-f5mcp7g]
category: core/graph
verify: run cargo test e2e::why_counts_what_other_stores_wait_on
seq: 56
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: done
created: 2026-12-24T01:31Z
---
Part 1. `why <id>` prints `unlocks N (depth D)` from `src/graph.rs`'s closure over the store's
live `needs` (`cli/graph.rs`, the placement line), and prime's graph line takes
`unlocks most <id> (N)` from the same rows (`src/pulse.rs`). Another store's tasks that wait on
this one are not in those rows, so 51 reads as 0.

Two shapes, as the ask allows:

1. With a registry, compute the three counts over the union for `why` and the graph line.
2. Keep the local count and say what it covers: `unlocks 0 here`, with the verb that counts
   across stores.

Constraints to hold: the `graph` view's columns are FORMAT.md §Views, a versioned contract a
third-party reader implements, so a local `q` over `graph` must not change meaning with the
machine it runs on; and prime has a 100 ms budget at 1K tasks (gate §7). Shape 1 for `why`
(one task, no budget) and shape 2 or 1 for prime by what the perf gate measures is the likely
split. Needs the owed-to-others task first: it settles how a local read sees foreign edges.

## log
- 2026-12-24T01:31Z created
- 2026-12-24T14:32Z handoff by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T15:27Z handoff by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T15:28Z handoff by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T15:55Z open→doing — claimed by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T17:56Z doing→open
- 2026-12-24T17:56Z handoff by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T18:06Z open→done — verify exit 0 @ ecfcc5c+4
