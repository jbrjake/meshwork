---
id: mw-wkkw00a
title: Make a union merge of two handoffs on one task fail loudly
status: open
category: core/edit
parent: mw-sk392hz
verify: run cargo test e2e::union_merge_of_two_handoffs_is_loud
docs:
  - FORMAT.md#merge-semantics
seq: 195
created: 2026-12-07T14:53Z
---

Two clones each run set --handoff on one task. The key line handoff: | is the same on both sides, so the union merge keeps it once and puts both texts under it: exit 0, valid YAML, lint clean, and prime leads with two briefs run together (git merge-file --union gives g1, h1 under one key, whether the handoff was new or replaced). FORMAT.md's merge semantics names this as what is left after the placement rule. A lint finding has something to read: the log carries a handoff entry from each side.

## log
- 2026-12-07T14:53Z created
