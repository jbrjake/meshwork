---
id: mw-xcmp7b8
title: "Keep set --docs from leaving the same link twice — a replace onto a link the task already carries drops the old one, and an append of one it has changes nothing"
status: done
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
- 2026-12-02T20:36Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:52Z doing→done — verify exit 0 @ a9a7b29+14

## comments
- 2026-12-02T20:39Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] `apply_docs` in `src/cli/set.rs` runs the `--docs` edits over the links the task carries, as parsed. An append of a carried link, or a replace of a link by itself, is skipped and printed as `<id> docs: <link> is already linked, nothing changed` (`already_linked` under `--json`); `docs set` prints only when the text changed, and an unchanged file is not rewritten. A replace onto a carried link removes the old one (`edit::remove_block_item` on a block list). `e2e::set_docs_never_duplicates_a_link` holds both list shapes; red on the binary before the fix (`#doors` twice), and red again with the carried-link guard disabled. Landed in one change with mw-m0fcxtb: the same function, and this test's flow-list half needs that fix. DESIGN's `set` row and `references/authoring.md` say it.
