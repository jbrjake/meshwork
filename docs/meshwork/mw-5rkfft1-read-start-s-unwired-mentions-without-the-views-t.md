---
id: mw-5rkfft1
title: "Read start's unwired mentions without the views — the Rust mention scan prime uses, and a start row in the bench baseline"
status: open
category: core/lifecycle
parent: mw-1z01ga4
discovered-from: mw-nkkqybs
verify: "all(run cargo test start_unwired_listing_matches_implicit_edge_without_views, contains bench-baseline.json /start_1k/)"
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
  - docs/DESIGN-meshwork.md#14-gate--verify_meshworksh-mw-j5
seq: 505
created: 2026-11-13T22:21Z
handoff: |
  The owner asked for this in the transcript of 2026-11-13: "we need a
  task to speed up start, 0.2s slower is not good."
  
  Where the cost is: src/cli/transition.rs `unwired_around` loads the
  store and calls `lint_views::unwired_around`, which builds a session and
  registers the `mentions` and `facts` views to run
  `lint_views::IMPLICIT_SQL`. Planning those views is the 0.2 s (release)
  and 0.5 s (debug) measured on this store.
  
  Where the answer already is: src/pulse.rs `mentioned_gids(text, repo,
  own_gid, known)` is the view tokenizer's Rust twin, pinned by
  `mentions_tokenize_like_the_view`. `start` already holds the parsed
  store. The pairs `implicit-edge` reports are: a live task whose handoff,
  body, a comment or a log note names another live task, with no edge of
  any kind between the two in either direction; a log mention counts only
  when some log note other than a `lint --fix:` one names the task. Build
  that over `store.entries` for the one task being started, both
  directions, and keep `lint` on the SQL — the equivalence test in the
  verify is what holds the two together.
  
  Nothing is written yet. The verify names the e2e test to write and a
  `start_1k` row in bench-baseline.json; the bench is benches/startup.rs,
  `UPDATE_BASELINE=1 scripts/check-perf.sh` reseeds the baseline, and the
  perf tests themselves are ignored outside the release gate, which is why
  the verify pins the row and not a perf test. Use a verify on the bench
  task that spawns nothing, so the row is `start`'s own cost.
  
  Rules this session paid for:
  - A line the README pastes keeps its bytes; new output goes on new
  lines. `./scripts/check-readme-transcripts.sh` is the seconds-long
  check. CLAUDE.md has the rule. The README has uncommitted edits in the
  tree — the owner's to commit, never ours.
  - `start` first, then the red test, then the code.
  - A gate run takes about five minutes and blocks edits to src/, tests/,
  docs/meshwork/ and SKILL.md. Read `gate exit=` from the log, never the
  background task's exit code.
  - SKILL.md's body is at 8,166 of 8,192 bytes, and
  `arch::skill_names_every_verb_and_flag` needs each verb name unbroken by
  a line wrap.
  - A handoff or comment that names a task with no edge to it is an
  `implicit-edge` warning. Notes about the umbrella's other children are
  on the umbrella, in its comments, with the owner's answers to this
  session's questions.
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
