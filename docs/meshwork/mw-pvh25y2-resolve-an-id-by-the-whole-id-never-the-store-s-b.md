---
id: mw-pvh25y2
title: "Resolve an id by the whole id, never the store's bare alias"
parent: mw-sk392hz
category: core/store
seq: 80
verify: run cargo test e2e::bare_alias_is_not_an_id
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 7. `src/store.rs:341-357` (`find_in_dir`) matches `starts_with("{id}-")`, so the alias alone matches every task file and the first sorted one is taken. `drop mw --reason …` drops it, `comment` and `set` write to it, and each echoes the alias back as the id; `why` and `tree` say not found.

## log
- 2026-12-06T16:49Z created
