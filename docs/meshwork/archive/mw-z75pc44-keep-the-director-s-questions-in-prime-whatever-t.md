---
id: mw-z75pc44
title: Keep the director's questions in prime whatever the length of the weather
parent: mw-sk392hz
category: product/prime
seq: 210
verify: run cargo test e2e::prime_keeps_questions_under_a_long_weather
docs: [docs/pending/REVIEW-v0.6.0.md#logic, docs/DESIGN-meshwork.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 17, one reproduction. The weather prints a row for every `doing` and `blocked` task with no cap (`src/cli/prime_render.rs:160-184`) and sits above the questions (`:566`); the cut in `src/cli/prime.rs:237-246` then takes the questions, the claims block and `next →`. At 46 blocked tasks the digest carried no question and exit was 0, while `--json prime` still held it. DESIGN §7b says no budget cut shortens the block.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T15:00Z open→doing — claimed by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:14Z doing→done — verify exit 0 @ e2ff036+27

## comments
- 2026-12-07T15:14Z [claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)] Fixed as one more step at the end of prime's budget ladder (pulse::fit): the weather's doing and blocked rows go down to 6 under a line that counts the rest. It is last, not first: first made every later cut unreachable, and the three tests that drive those cuts through a long weather could not reach them. The truncation tail is still the last resort; no test reaches it now, since every block above it has a cap.
