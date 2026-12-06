---
id: mw-bh5d13e
title: "Name `portfolio spec list` in the skill, and hold every sub-verb to its whole path"
parent: mw-n4csnfp
category: skill
seq: 10
verify: "all(contains .claude/skills/meshwork/references/spec.md /portfolio spec list/, run cargo test skill_names_every_verb_and_flag)"
docs:
  - .claude/skills/meshwork/references/spec.md#pin-list-audit
status: done
created: 2026-12-06T14:04Z
---
`portfolio spec` has two sub-verbs, `list` and `audit`. The skill names only
`portfolio spec audit`: on SKILL.md's map row for `references/spec.md`, in
that file's command block, and in the union table of `references/asks.md`.
`portfolio spec list <repo>#<doc>` works and differs from `spec list`: it
counts every store's pins, where `spec list` counts this store's.

`arch::skill_names_every_verb_and_flag` did not catch it. For a verb three
deep it looks for the last two words of the path, so `portfolio spec list`
passes on the plain `spec list` the skill already has.

Done: the test looks for a sub-verb's whole path and is watched red; the
skill names `portfolio spec list` wherever it names the audit; the test is
green.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
