---
id: mw-ywtr0xq
title: Add set --label so a label on an existing task has a verb
status: done
category: core/authoring
discovered-from: mw-5mfaekv
verify: run cargo test e2e::set_label
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
  - .claude/skills/meshwork/references/authoring.md
seq: 20
created: 2026-12-06T16:19Z
parent: mw-2xxacs1
---

add takes --label (repeatable); set has no flag for it, so labels on a task that already exists can only be changed by hand-editing the file. README.md line 474 says fields can all be set by the CLI with add at creation and set after; labels are the one that cannot. Found by the v0.6.0 review.

Open in the design, to settle before code: set --relates appends and set --docs takes an old/new pair to replace; a label needs a way to be removed as well as added, and the flag's shape for removal is not ruled.

Lands with its line in references/authoring.md and DESIGN section 6 in the same commit; set is already granted in the skill's frontmatter.

## log
- 2026-12-06T16:19Z created
- 2026-12-07T04:01Z open→doing — claimed by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T04:05Z doing→done — verify exit 0 @ 8a0ef74+28

## comments
- 2026-12-07T04:00Z [claude (d0dd50a2-6536-417c-8455-fc7c2746614a)] director, 2026-12-07, asked in session which shape set --label takes for removal (options put: --label adds with a new --unlabel to remove; the --docs shape, --label <old> <new>; --label replacing the whole list): "--label / --unlabel (Recommended)". So: set --label <l> adds without duplicates, set --unlabel <l> removes, both repeatable, and both may sit in one call.
