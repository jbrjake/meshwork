---
id: mw-m0fcxtb
title: "Keep set --docs from corrupting a task whose docs is an inline list — the append writes a dash item under docs [x], and the file no longer parses"
category: core/authoring
seq: 125
parent: mw-pgdgnfm
discovered-from: mw-vzw5bc8
relates: [mw-xcmp7b8]
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
verify: run cargo test set_docs_appends_onto_an_inline_list
status: done
created: 2026-12-02T20:05Z
---
Found 2026-12-02 moving mw-vzw5bc8 into the release tree: `set mw-vzw5bc8 --docs
README.md#work-loop` printed `docs set` and left

```
docs: [.claude/skills/meshwork/references/verifies.md#shapes]
  - README.md#work-loop
```

which does not parse: `lint` reports `error[parse] … did not find expected key`, and `verify`
refuses the task as invalid. Repaired by hand the same turn.

Reproduced on a scratch store with HEAD's debug binary: a task carrying `docs: [a.md#x]`, then
`set <id> --docs b.md#y`, gives the same parse error. The same append onto a block list (`docs:`
then `  - a.md#x`) parses, and `set --relates` onto `relates: [x]` appends inside the brackets
and parses, so the fault is the `--docs` path alone.

Exposure: 148 live task files across 9 stores under the code root carry `docs: [` today; each
breaks on its next `set --docs` append, and `set` reports success.

Done: an append onto an inline `docs:` list leaves a file that parses and carries both links, as
`--relates` already does; the test the verify names holds both list styles.

## log
- 2026-12-02T20:05Z created
- 2026-12-02T20:36Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:52Z doing→done — verify exit 0 @ a9a7b29+16

## comments
- 2026-12-02T20:39Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] `edit::is_flow_list` tells a flow list (`docs: [a]`, `[]`, or one running over further lines) from a block list, and `set --docs` rewrites a flow list whole with `set_list` from the parsed links, the way `--relates` does, for appends and replaces both. So a quoted item holding a comma stays one item; the old replace path split on every comma. A block list still gains or changes one line with every other byte kept. `e2e::set_docs_appends_onto_an_inline_list` holds one item, none, two lines, a quoted comma, a replace, and the block list; red before the fix on the reported shape, and red again when a flow list was recognised only if closed on its key line (the parse error of the report, "did not find expected key"). Landed with mw-xcmp7b8.
