---
id: mw-r60hcpg
title: Say what happens to an open director question when its task is closed or dropped
parent: mw-sk392hz
category: core/lifecycle
seq: 140
verify: run cargo test e2e::close_says_an_open_director_question_went_unanswered
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
blocked-reason:
handoff: |
  Seven logic findings of the v0.6.0 review are fixed, each on its own
  green
  gate and commit (7efec2b, 7c91168, 16c9b56, d4c9390, f596520, 191ea8e,
  7086ea4); none is pushed. `tree` on this task's grandparent shows what
  is
  left; this task is the next of its siblings by seq.
  
  This task's reading is settled: its comments hold the reply, and the
  verify is already renamed for it. `close` and `drop` on a task that
  holds
  a question go through; each says, on a line of its own, that the
  question
  went unanswered, and the log line records it. Where: `scrub_on_close` in
  src/cli/close.rs removes the key in silence, and the `(_, _) if
  task.status == Status::Blocked` arm of `transition` in
  src/cli/transition.rs does the same for `drop`. The archived file must
  not keep `blocked-reason: a question for the director` with no question
  behind it: lint reports that as prose. A line the README pastes keeps
  its
  bytes, so the new text goes on lines of its own; run
  ./scripts/check-readme-transcripts.sh before the gate.
  
  What the fixes left that later tasks can lean on:
  - `src/cycle.rs`: `closing(edges, from, to)` returns the loop a new edge
  would close; `dep add`, `set --parent` and `add --batch` call it.
  - `store::find_in_dir` resolves by `parse::id_from_filename`, the whole
  id; a prefix is no longer a match anywhere.
  - `edit::set_scalar` goes through `replace_block`, so every scalar
  writer
  takes a block value whole; `block_end` is the walk to reuse.
  - `hooks/session-start.sh`: `runs()` is the one test of a binary, and
  every way a fetch fails leaves through `why`.
  - `session::Claimant::resolve` is the one identity chain for `start` and
  `prime`; `standing` marks a name that is the store's default author.
  - tests: `tests/suite/e2e_cycles.rs` holds `hand_write_needs`,
  `hand_write_parent` and `CYCLE_BOUND` for stores a merge damaged.
  
  Three traps met on the way: a new `src/*.rs` must be added to
  `MODEL_MODULES` in `tests/suite/arch.rs` or gate section 3 fails; a
  background gate run must end on the gate itself, never a trailing
  `echo`,
  or the notification reports the echo's exit 0; and a test that pins
  `start`'s whole output now passes `--as`, since a start under the
  default
  author prints one more line.
---
Finding 11. Plain `reopen` is refused on a task that holds a question, but `close` prints `blocked→done (verify exit 0)` and removes it (`src/cli/close.rs:97-99`), and `drop` then `reopen` removes it through `src/cli/transition.rs:497-503`. Nothing is said, no answer is recorded, and the archived file keeps `blocked-reason: a question for the director`, which lint then reports as prose with no question behind it.

To settle before code: whether `close` and `drop` refuse as `reopen` does, or go through and say the question went unanswered. The test name takes the first reading.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z open→blocked — a question for the director: When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost.
- 2026-12-07T03:41Z blocked→open — director answered
- 2026-12-07T03:50Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)

## comments
- 2026-12-07T03:41Z [claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)] director, asked "When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost.": "2: B. — option (b) as put to him: close and drop go through, and say and log that the question went unanswered."
