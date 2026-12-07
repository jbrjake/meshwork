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
handoff: |
  Ten logic findings of the v0.6.0 review are fixed, each on its own green
  gate and commit; the last three are 8a0ef74 (a close or drop says and
  logs an unanswered director question), c168791 (the waive reason is
  checked) and 6b5cca5 (no archive move replaces a file). 9f5069e, between
  them, is set --label / --unlabel, from the same review under another
  parent. None is pushed. `tree mw-sk392hz` shows what is left; this task
  is the next of its siblings by seq.
  
  Nothing is written for this one: no test, no code. The body's
  reproduction is the test to write first, as two clones merged under the
  store's `merge=union` attribute; `tests/suite/e2e_merge.rs` has the
  helpers (`origin_and_clone_a`, `clone_b`, `commit_push`, `merge_origin`)
  and `merge_union_poison` as a model. The body's last sentence is the
  lead: where `set_scalar`, `set_list` and `append_block_item` in
  src/edit.rs place a new key or a list item decides whether two sides can
  interleave. Two readings to weigh before code, and to put to the
  director with the evidence if they differ in what they cost: make the
  placement such that the merge cannot fold (a list item never lands
  directly under another side's new scalar), or let it fold and have lint
  name it. FORMAT.md's merge semantics is the contract either way and
  changes in the same commit.
  
  What this session's fixes left that later tasks can lean on:
  - `store::refuse_occupied(path, terminal, id)` is asked before a verb
  writes, and `relocate_for_status` refuses an existing target as the
  backstop.
  - `director_question::unanswered(task)` is the question a blocked task
  still holds; `unanswered_entry` and `print_unanswered` are its log entry
  and its stdout line.
  - `set.rs`: `apply_labels` runs before the first edit, so a refusal
  there refuses the whole call; a new list flag can follow it.
  - `close.rs`: `check_waive_reason` is the one door for a waive reason.
  
  In the tree, uncommitted, from sessions on 2026-12-02 and 2026-12-05,
  and left as found: docs/pending/SPIKE-prioritization-rubric.md (Appendix
  A), docs/pending/PROPOSAL-citation-pins.md, scripts/pins/,
  scripts/rubric/ and the archived task file of the citation-pins design,
  whose verify names docs/PROPOSAL-citation-pins.md where the file is
  under docs/pending/. Commit by explicit path so none of it rides along.
---
Finding 15, one reproduction. Side A runs `set --docs README.md`; side B runs `set --cat engine/doors --docs docs/other.md`. The merge is clean and the YAML valid: `category: engine/doors` is followed by A's indented `- README.md`, so the category reads `engine/doors - README.md`, the link is gone, and lint reports nothing. FORMAT.md's merge semantics names duplicate keys as the failure; this merge produces none. Where a verb places a new key or a list item decides whether two sides can interleave this way.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T04:14Z handoff by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T04:14Z handoff by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
