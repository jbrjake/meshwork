---
id: mw-5rkfft1
title: "Read start's unwired mentions without the views — the Rust mention scan prime uses, and a start row in the bench baseline"
status: done
category: core/lifecycle
parent: mw-1z01ga4
discovered-from: mw-nkkqybs
verify: "all(run cargo test start_unwired_listing_matches_implicit_edge_without_views, contains bench-baseline.json /start_1k/)"
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
  - docs/DESIGN-meshwork.md#14-gate--verify_meshworksh-mw-j5
seq: 505
created: 2026-11-13T22:21Z
---

`start` lists the live tasks named with no edge to the one being started. It finds them by
registering the `mentions` and `facts` views after its write — the query `lint` runs for
`implicit-edge`. On this store, about 300 tasks, that read alone measured 0.5 s in the debug build
and 0.2 s in release, and the e2e suite went from about 22 s to about 35 s across the `start`
calls its tests make.

The owner, 2026-11-13: "we need a task to speed up start, 0.2s slower is not good."

`prime` already answers a mention question inside its own budget without the views:
`src/pulse.rs` has `mentioned_gids`, a Rust twin of the view's tokenizer, pinned to it by
`mentions_tokenize_like_the_view`. `start` can read its pairs the same way from the store it has
already loaded.

Done:

- `start` registers no view. The unwired rows come from the parsed store, through the tokenizer
  `prime` uses.
- The rows are still `implicit-edge`'s: a test starts tasks over a store with mentions in a body,
  a handoff, a comment and a log note, wired and unwired, live and done, and asserts `start`'s
  list equals what `lint --explain implicit-edge` names for that task — including the log notes
  `lint --fix` wrote, which do not count.
- `start` has a row in `bench-baseline.json` beside `ready_1k_cold` and `prime_1k`, measured on
  the 1K-task bench store by `benches/startup.rs` and walled by `scripts/check-perf.sh`. The row
  is the cost of `start` with a verify that spawns nothing.
- DESIGN §6's `start` row says where the rows come from and drops the 0.2 s figure.

## log
- 2026-11-13T22:21Z created
- 2026-11-13T22:24Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:46Z open→doing — claimed by claude (a0211ecd-998d-44d0-907b-363b26543281)
- 2026-11-13T23:05Z doing→done — verify exit 0 @ b7761b6+2

## comments
- 2026-11-13T23:05Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] What landed.
  
  `start` registers no view. `src/unwired.rs` (`unwired::around`) reads the pairs from the parsed store: the task's own handoff, body, comments and log notes tokenized through `pulse::mentioned_gids` against every live task, and each other live task's prose tokenized for this one id — only when the prose holds the id at all, a substring test ahead of the tokenizer. An edge of any kind, either way, removes the pair; a log mention counts only when a note `lint --fix` did not write carries the id. `lint` keeps the SQL, which stays the specification; `lint_views.rs` is back to asking the views questions and nothing else.
  
  What holds the two equal: `e2e::start_unwired_listing_matches_implicit_edge_without_views`. One hub task, a mention of it in a body, a handoff, a comment and a block reason; a `lint --fix` line alone, and one beside a hand-written note that runs the id into another word; a task wired to it by each of `relates`, `needs`, `discovered-from` and `parent`, and one it relates to; a done task at either end. The hub's list is spelled out, six ids, and checked against lint's pairs and against `start --json`; seven more tasks are started and each list compared to lint's. It ends by reading `src/cli/transition.rs` and `src/unwired.rs` for the names a view read needs — `lint_views`, `crate::views`, `session_for`, `datafusion`, `query_blocking` — and finds none.
  
  Seen red three ways before it was trusted: against the SQL path every equality held and it failed only on "src/cli/transition.rs names lint_views"; with the `lint --fix` rule taken out of the scan the hub listed seven; with the incoming-edge test taken out it listed ten.
  
  Measured, release build, median of 7:
  
  - 1K comment-tailed synthetic tasks (`perf::start_1k`, each rep a task of its own that names another, behind `verify: exists never-written.txt`): 90 ms on the view path, 24 ms on the scan.
  - A copy of this store, 315 task files, the two binaries saved side by side: 69 ms before, 13 ms after, the same row listed by both.
  
  The row is `"start_1k": 24` in bench-baseline.json, added by hand so the five other rows keep their values; `scripts/check-perf.sh` reads 23 ms against a 36 ms wall. The test also asserts under 100 ms, the `ready` and `prime` budget, and DESIGN §14's row 7 and the gate's section title name it.
  
  Two things in this task's text were wrong and are corrected here, not there. The rows of bench-baseline.json come from the `perf::` tests in tests/suite/perf.rs through `scripts/check-perf.sh`; `benches/startup.rs` prints the engine constant and feeds no row. And `scripts/check-perf.sh` is run by hand: neither the gate nor a hook calls it. The gate's §7 enforces the absolute budgets only, and 100 ms would not have caught the view path at 90 — the baseline row is what does.
  
  Found beside it and fixed in the same commit: gate §7 passed with nothing after the word. Its evidence line read `grep '^perf-median '`, and under `--nocapture` the marker follows the harness's own `test perf::x ... ` on the same line, so the pattern matched nothing and the medians never reached the gate log. It now matches the marker wherever it lands, as `scripts/check-perf.sh` already did.
  
  The first gate run failed on `arch::model_boundary_list_is_complete`: a new model module is listed in `MODEL_MODULES` or the boundary test does not read it. `unwired.rs` is listed.
  
  One false reading on the way, mine: the before-measurement was built in a git worktree with CARGO_TARGET_DIR pointed at this checkout's target/. Cargo then took the worktree's release artifacts as fresh for this tree, and the next `check-perf.sh` here ran the old code and reported `start_1k 87ms`. `cargo clean --release -p meshwork` cleared it. No number above comes from that state.
