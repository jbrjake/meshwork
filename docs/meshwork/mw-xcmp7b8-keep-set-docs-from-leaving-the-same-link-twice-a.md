---
id: mw-xcmp7b8
title: "Keep set --docs from leaving the same link twice — a replace onto a link the task already carries drops the old one, and an append of one it has changes nothing"
status: open
category: core/authoring
discovered-from: mw-zhdypdz
verify: run cargo test set_docs_never_duplicates_a_link
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
created: 2026-11-18T14:45Z
seq: 120
parent: mw-pgdgnfm
---

`set <id> --docs <old> <new>` replaces one link in place. When the task already carries `<new>`, the replace leaves it there twice: `show` prints the same `doc:` line on two rows, and `start` counts one link more than the task has.

Seen on 2026-11-18 at f0d8125, in a scratch store while checking the examples in `references/authoring.md`: a task filed with `--docs docs/DESIGN.md#doors`, then `set --docs docs/DESIGN.md#design` (appended), then `set --docs docs/DESIGN.md#design docs/DESIGN.md#doors`. `show` printed `doc: docs/DESIGN.md#doors` twice. `--relates` already appends without duplicates.

Done:

- A replace onto a link the task already carries removes the old link and leaves the new one once.
- An append of a link the task already carries changes nothing and says so.

## log
- 2026-11-18T14:45Z created
