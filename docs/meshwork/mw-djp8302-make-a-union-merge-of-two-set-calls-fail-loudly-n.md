---
id: mw-djp8302
title: "Make a union merge of two set calls fail loudly, never fold one field into another"
parent: mw-sk392hz
category: core/edit
seq: 190
verify: run cargo test e2e::union_merge_of_two_sets_is_loud
docs: [docs/pending/REVIEW-v0.6.0.md#logic, FORMAT.md]
status: open
created: 2026-12-06T16:49Z
---
Finding 15, one reproduction. Side A runs `set --docs README.md`; side B runs `set --cat engine/doors --docs docs/other.md`. The merge is clean and the YAML valid: `category: engine/doors` is followed by A's indented `- README.md`, so the category reads `engine/doors - README.md`, the link is gone, and lint reports nothing. FORMAT.md's merge semantics names duplicate keys as the failure; this merge produces none. Where a verb places a new key or a list item decides whether two sides can interleave this way.

## log
- 2026-12-06T16:49Z created
