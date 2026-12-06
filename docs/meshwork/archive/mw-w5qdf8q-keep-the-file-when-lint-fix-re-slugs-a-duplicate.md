---
id: mw-w5qdf8q
title: Keep the file when lint --fix re-slugs a duplicate id whose name lacks the id
parent: mw-hj3sx0k
category: core/lint
seq: 30
verify: run cargo test e2e::fix_keeps_a_duplicate_named_without_its_id
docs:
  - docs/pending/REVIEW-v0.6.0.md#critical
status: done
created: 2026-12-06T16:49Z
---
Finding 2. `src/lint_dupes.rs:301-303` builds the new name with `replacen(old_id, new_id, 1)`, writes it, then removes the old path. A file whose name does not contain the id (`new-task.md`, a task copied by hand) gets the same name back, so it is written and then deleted, under `fixed 1 file(s)`. The repair names the file from the new id and its slug, and never removes the path it has just written.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T16:59Z open→doing — claimed by claude (811097e7-8dbc-4108-a2a5-fb2a51f718c5)
- 2026-12-06T17:03Z doing→done — verify exit 0 @ 1f207b5+22
