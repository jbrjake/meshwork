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
status: doing
created: 2026-12-24T01:31Z
claimed-by: claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
handoff: | # 2026-12-24T15:28Z claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
  Portfolio's ask po-yjxepa2 on 2026-12-24: parts 4, 2 and 3's proposal
  are done (146d99c,
  a752fcd, c97ffc8), and the director ruled the proposal the same day:
  *"go for it, program
  read as verb. both as seeds. but document the sql it uses."* All of it
  is local and unpushed.
  
  This task is part 1 of the ask, the last of its code: union counts in
  `why` and prime's
  `unlocks most`. The program read's build is filed beside it under the
  umbrella, in order by
  its own edges, and does not wait on this: `tree mw-nybkmst` shows both.
  
  This task, as far as it is proven:
  - `why <id>` prints `unlocks N (depth D)` from `placement_line` and
  `placement_json` in
  `src/cli/graph.rs`, over a `GraphRow` computed from this store alone.
  Prime's
  `unlocks most <id> (N)` is `top_unlocker` in `src/pulse.rs`, over the
  same local rows.
  - `crate::graph::compute(stores, foreign)` over the whole union gives
  the union's `unlock`,
  `depth`, `needed_by_open` and `needed_by_foreign`;
  `graph::graph_rust_matches_view` holds it
  to the view. `crate::addressed::union()` is the load prime and `ready`
  already make.
  - That union is not alias-canonicalised: `registry::canonicalise_refs`
  runs only in
  `src/cli/portfolio.rs`. `portfolio q` counts a need written under a
  repo's former name, so
  the union rows must be canonicalised (in memory) before they are
  compared with it. Part 2
  met the same thing and matched names through `addressed::names_of`.
  - The pattern that worked for part 2: compute the local pulse, then
  overwrite the columns only
  the union can count (`pulse_for` in `src/cli/prime.rs`). `UNION_COLUMNS`
  in
  `tests/suite/e2e_pulse.rs` is the list `prime_pulse_asks_match_union`
  holds to
  `portfolio q`; every other column is still held to the local `q`.
  
  What remains:
  - Red first: `e2e::why_counts_what_other_stores_wait_on`.
  `portfolio_fixture()` with
  `write_waiting` (tests/suite/e2e_ready_scope.rs) makes an alpha task
  wait on a beta one, as
  `owed_to_others_agrees_with_ready_for` does; a chain of two gives a
  depth to check.
  - `why`: with a registry, the placement line from the union's row for
  the task. It has no
  time budget. Say on the line when the count is this store's alone (no
  registry).
  - Prime's `unlocks most`: measure before choosing. The perf gate's prime
  fixture has no
  registry, so it cannot see the cost; time `prime` in this checkout,
  where the union is
  7,994 tasks in 18 stores. If a union graph is too slow for prime, the
  line says the count
  is this store's.
  - `stats` reads one store and prints `owed to others` and `unlocks most`
  from it. Decide with
  the same rule and say which.
  - The `graph` view's columns are FORMAT.md's contract: a local `q` over
  `graph` must not
  change with the machine it runs on.
  - DESIGN §6's `why` row and §7's weather paragraph, TRACE.
  
  The loop: red test, code, `cargo fmt`, `cargo clippy --all-targets`,
  `./scripts/smoke.sh`,
  `./scripts/check-readme-transcripts.sh`, then the gate in the background
  with no source edit
  while it runs, commit the code, `close`, commit the store. On 2026-12-24
  the machine's load
  was 40 to 60 and the gate's perf section failed twice on its own; a job
  that looped the
  15-second perf section and ran the whole gate once it passed went green
  within two probes,
  four times.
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
