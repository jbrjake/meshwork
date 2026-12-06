---
id: mw-z75pc44
title: Keep the director's questions in prime whatever the length of the weather
parent: mw-sk392hz
category: product/prime
seq: 210
verify: run cargo test e2e::prime_keeps_questions_under_a_long_weather
docs: [docs/pending/REVIEW-v0.6.0.md#logic, docs/DESIGN-meshwork.md]
status: open
created: 2026-12-06T16:49Z
---
Finding 17, one reproduction. The weather prints a row for every `doing` and `blocked` task with no cap (`src/cli/prime_render.rs:160-184`) and sits above the questions (`:566`); the cut in `src/cli/prime.rs:237-246` then takes the questions, the claims block and `next →`. At 46 blocked tasks the digest carried no question and exit was 0, while `--json prime` still held it. DESIGN §7b says no budget cut shortens the block.

## log
- 2026-12-06T16:49Z created
