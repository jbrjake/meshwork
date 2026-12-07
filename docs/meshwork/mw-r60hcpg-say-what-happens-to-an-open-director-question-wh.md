---
id: mw-r60hcpg
title: Say what happens to an open director question when its task is closed or dropped
parent: mw-sk392hz
category: core/lifecycle
seq: 140
verify: run cargo test e2e::close_refuses_an_open_director_question
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: blocked
created: 2026-12-06T16:49Z
blocked-reason: a question for the director
director-question: "When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost."
---
Finding 11. Plain `reopen` is refused on a task that holds a question, but `close` prints `blocked→done (verify exit 0)` and removes it (`src/cli/close.rs:97-99`), and `drop` then `reopen` removes it through `src/cli/transition.rs:497-503`. Nothing is said, no answer is recorded, and the archived file keeps `blocked-reason: a question for the director`, which lint then reports as prose with no question behind it.

To settle before code: whether `close` and `drop` refuse as `reopen` does, or go through and say the question went unanswered. The test name takes the first reading.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z open→blocked — a question for the director: When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost.
