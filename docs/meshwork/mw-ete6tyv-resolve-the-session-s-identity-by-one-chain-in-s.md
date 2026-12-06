---
id: mw-ete6tyv
title: Resolve the session's identity by one chain in start and in prime
parent: mw-sk392hz
category: core/claims
seq: 130
verify: run cargo test e2e::claim_identity_is_one_chain
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 10. `start` resolves `--as`, then `MESHWORK_AUTHOR`, then the store's `default_author` (`src/cli/transition.rs:85`); `prime` reads the environment only (`src/cli/prime.rs:165`, `src/cli/prime_doing.rs:86`). With no `MESHWORK_AUTHOR`, two sessions are one claimant to `start` (the second is told `is already doing — claimed by <git user>; nothing changed`, exit 0), and the claimant's own `prime` lists its task under `claimed <24h ago, may be running — leave`. `init` writes `default_author` into every store, and the shim sets the variable only for the session ids it knows.

To settle before code: what a session with no session id is to the claims rule. One reading is that `default_author` identifies a person, never a session, so `start` under it says it cannot tell two sessions apart.

## log
- 2026-12-06T16:49Z created
