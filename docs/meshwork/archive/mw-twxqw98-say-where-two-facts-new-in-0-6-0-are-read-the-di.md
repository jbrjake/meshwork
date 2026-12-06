---
id: mw-twxqw98
title: "Say where two facts new in 0.6.0 are read — the director's held question in queries.md, the triage age's config key in lint.md"
parent: mw-n4csnfp
category: skill
seq: 50
verify: "all(contains .claude/skills/meshwork/references/queries.md director_question, contains .claude/skills/meshwork/references/lint.md triage_days)"
docs:
  - .claude/skills/meshwork/references/queries.md#asking-the-store-a-question
status: done
created: 2026-12-06T14:04Z
---
The skill names both and locates neither:

- A question held with `block --director` prints under its task in
  `blocked` and is the column `tasks.director_question`. The question table
  in `references/queries.md` has no row for "what is waiting on the
  director".
- `references/lint.md` says `ready-stale` fires "past the triage age" and
  never says what sets it: `[decay] triage_days` in
  `docs/meshwork/config.toml`, 14 when unset.

Done: one row in queries.md, one clause in lint.md.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
