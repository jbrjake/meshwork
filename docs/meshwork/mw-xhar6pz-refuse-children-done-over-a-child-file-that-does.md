---
id: mw-xhar6pz
title: Refuse children done over a child file that does not parse
parent: mw-sk392hz
category: core/verify
seq: 230
verify: run cargo test e2e::children_done_refuses_an_unreadable_child
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `src/verify_exec.rs:82-84` skips a child that is not `ParsedTask::Valid`, so an umbrella with one closed child and one live child whose frontmatter is broken verifies green. An unreadable child refuses by name, as a missing file does for `lacks`.

## log
- 2026-12-06T16:49Z created
