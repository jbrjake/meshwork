---
id: mw-rnjhzsd
title: "Replace every line of a block value when set, block or reopen rewrites the key"
parent: mw-sk392hz
category: core/edit
seq: 110
verify: run cargo test e2e::set_replaces_a_block_value_whole
docs: [docs/pending/REVIEW-v0.6.0.md#logic, FORMAT.md]
status: open
created: 2026-12-06T16:49Z
---
Finding 9. `src/edit.rs:79-100` (`set_scalar`) replaces the key line only. `add --batch` writes `verify: |`, `title: >-` and `blocked-reason: |` through as given, and after `set --verify 'exists f.txt'` the value reads `exists f.txt test -f f.txt && …` under `verify set`. FORMAT.md says a block value's writer takes every line of it.

## log
- 2026-12-06T16:49Z created
