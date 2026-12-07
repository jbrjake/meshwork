---
id: mw-ete6tyv
title: Resolve the session's identity by one chain in start and in prime
parent: mw-sk392hz
category: core/claims
seq: 130
verify: run cargo test e2e::claim_identity_is_one_chain
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
blocked-reason:
---
Finding 10. `start` resolves `--as`, then `MESHWORK_AUTHOR`, then the store's `default_author` (`src/cli/transition.rs:85`); `prime` reads the environment only (`src/cli/prime.rs:165`, `src/cli/prime_doing.rs:86`). With no `MESHWORK_AUTHOR`, two sessions are one claimant to `start` (the second is told `is already doing — claimed by <git user>; nothing changed`, exit 0), and the claimant's own `prime` lists its task under `claimed <24h ago, may be running — leave`. `init` writes `default_author` into every store, and the shim sets the variable only for the session ids it knows.

To settle before code: what a session with no session id is to the claims rule. One reading is that `default_author` identifies a person, never a session, so `start` under it says it cannot tell two sessions apart.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z open→blocked — a question for the director: With no session author (no MESHWORK_AUTHOR: a harness the shim does not know, or a person at a terminal), what is a session to the claims rule? start falls back to the store's default_author and prime reads the environment only, so two sessions are one claimant to start and the claimant's own prime tells it to leave its task. (a) One chain in both, and say when the identity is the store default and cannot tell sessions apart; (b) one chain in both, silently; (c) refuse start with no session author.
- 2026-12-07T03:41Z blocked→open — director answered
- 2026-12-07T03:41Z open→doing — claimed by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:49Z doing→done — verify exit 0 @ 7b7e032+28

## comments
- 2026-12-07T03:41Z [claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)] director, asked "With no session author (no MESHWORK_AUTHOR: a harness the shim does not know, or a person at a terminal), what is a session to the claims rule? start falls back to the store's default_author and prime reads the environment only, so two sessions are one claimant to start and the claimant's own prime tells it to leave its task. (a) One chain in both, and say when the identity is the store default and cannot tell sessions apart; (b) one chain in both, silently; (c) refuse start with no session author.": "1: A. — option (a) as put to him: one chain in both start and prime, and say when the identity is the store default and cannot tell sessions apart."
