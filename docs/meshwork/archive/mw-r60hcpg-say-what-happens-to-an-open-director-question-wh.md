---
id: mw-r60hcpg
title: Say what happens to an open director question when its task is closed or dropped
parent: mw-sk392hz
category: core/lifecycle
seq: 140
verify: run cargo test e2e::close_says_an_open_director_question_went_unanswered
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
blocked-reason:
---
Finding 11. Plain `reopen` is refused on a task that holds a question, but `close` prints `blocked→done (verify exit 0)` and removes it (`src/cli/close.rs:97-99`), and `drop` then `reopen` removes it through `src/cli/transition.rs:497-503`. Nothing is said, no answer is recorded, and the archived file keeps `blocked-reason: a question for the director`, which lint then reports as prose with no question behind it.

To settle before code: whether `close` and `drop` refuse as `reopen` does, or go through and say the question went unanswered. The test name takes the first reading.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z open→blocked — a question for the director: When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost.
- 2026-12-07T03:41Z blocked→open — director answered
- 2026-12-07T03:50Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:56Z open→doing — claimed by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T04:00Z doing→done — verify exit 0 @ b021a76+25

## comments
- 2026-12-07T03:41Z [claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)] director, asked "When a task holds a question for you, should close and drop refuse as plain reopen does, naming reopen --answer, or go through and say and log that the question went unanswered? Today both go through silently and the question is lost.": "2: B. — option (b) as put to him: close and drop go through, and say and log that the question went unanswered."
