---
id: mw-djp8302
title: "Make a union merge of two set calls fail loudly, never fold one field into another"
parent: mw-sk392hz
category: core/edit
seq: 190
verify: run cargo test e2e::union_merge_of_two_sets_is_loud
docs: [docs/archive/REVIEW-v0.6.0.md#logic, FORMAT.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 15, one reproduction. Side A runs `set --docs README.md`; side B runs `set --cat engine/doors --docs docs/other.md`. The merge is clean and the YAML valid: `category: engine/doors` is followed by A's indented `- README.md`, so the category reads `engine/doors - README.md`, the link is gone, and lint reports nothing. FORMAT.md's merge semantics names duplicate keys as the failure; this merge produces none. Where a verb places a new key or a list item decides whether two sides can interleave this way.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T04:14Z handoff by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T04:14Z handoff by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T14:41Z open→doing — claimed by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T14:53Z doing→done — verify exit 0 @ 907e555+26

## comments
- 2026-12-07T14:53Z [claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)] Fixed by placement, not by a lint code: edit::new_key_at writes a new key ahead of the frontmatter's trailing block values (a list of maps ahead of the trailing lists only; a new docs list still goes last). Measured with git merge-file --union on every pair of verb-written shapes: different keys now merge as both meant; the same list added beside other keys merges into a duplicate docs: key (lint duplicate-key); a handoff or covers block beside a new list ends in a parse error. Found on the way and worse than finding 15: one clone refreshing a trailing handoff while the other set a new key put the new handoff text inside the new key and kept the stale handoff, exit 0, lint clean; e2e::union_merge_keeps_a_new_key_out_of_a_refreshed_handoff holds it. Left, and filed: two clones that each write a handoff get both texts under one key.
