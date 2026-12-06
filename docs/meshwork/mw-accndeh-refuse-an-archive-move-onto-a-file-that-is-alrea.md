---
id: mw-accndeh
title: Refuse an archive move onto a file that is already there
parent: mw-sk392hz
category: core/store
seq: 220
verify: run cargo test e2e::archive_move_refuses_to_overwrite
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `src/store.rs:214` is a bare `fs::rename`. When the root and `archive/` both hold `<id>-<slug>.md` (a modify/delete merge resolved by keeping both), `close` replaces the archived copy, and so does `lint <id> --fix`.

## log
- 2026-12-06T16:49Z created
