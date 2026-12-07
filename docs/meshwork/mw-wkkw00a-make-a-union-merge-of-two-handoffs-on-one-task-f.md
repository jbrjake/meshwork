---
id: mw-wkkw00a
title: Make a union merge of two handoffs on one task fail loudly
status: blocked
category: core/edit
parent: mw-sk392hz
verify: run cargo test e2e::union_merge_of_two_handoffs_is_loud
docs:
  - FORMAT.md#merge-semantics
seq: 195
created: 2026-12-07T14:53Z
blocked-reason: a question for the director
director-question: "Two clones that each write a handoff on one task merge into one handoff holding both texts, with no error. Make it loud by (a) stamping the handoff key line so the merge leaves a duplicate key that lint --fix repairs, which changes that line's bytes in every task file, or (b) a new lint finding read from git history? Or leave it as FORMAT.md now states it?"
---

Two clones each run set --handoff on one task. The key line handoff: | is the same on both sides, so the union merge keeps it once and puts both texts under it: exit 0, valid YAML, lint clean, and prime leads with two briefs run together (git merge-file --union gives g1, h1 under one key, whether the handoff was new or replaced). FORMAT.md's merge semantics names this as what is left after the placement rule. A lint finding has something to read: the log carries a handoff entry from each side.

## log
- 2026-12-07T14:53Z created
- 2026-12-07T15:14Z open→blocked — a question for the director: Two clones that each write a handoff on one task merge into one handoff holding both texts, with no error. Make it loud by (a) stamping the handoff key line so the merge leaves a duplicate key that lint --fix repairs, which changes that line's bytes in every task file, or (b) a new lint finding read from git history? Or leave it as FORMAT.md now states it?

## comments
- 2026-12-07T15:00Z [claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)] Two designs, neither built. (a) Make the key line differ per write: YAML takes a comment after the block indicator, so set --handoff could write 'handoff: | # <stamp> <author>'; two clones' lines then differ, the merge leaves a duplicate key, and lint --fix (dup_keys::repair) drops the later block whole. Cost: the handoff key line's bytes change in every task file, and 'keeps the first' picks a side by merge order, where the log's later handoff entry is the better pick. (b) A lint finding read from git: more than one side of a merge touched handoff. Cost: a new lint code, and lint reading history. The choice changes file bytes or the lint surface, so it is the director's.
