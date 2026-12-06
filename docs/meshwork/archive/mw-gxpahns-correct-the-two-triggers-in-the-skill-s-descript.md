---
id: mw-gxpahns
title: "Correct the two triggers in the skill's description — the store is docs/meshwork/, and the digest opens with the repo's name"
parent: mw-n4csnfp
category: skill
seq: 30
verify: "all(contains .claude/skills/meshwork/SKILL.md /has a docs\\/meshwork\\/ directory/, lacks .claude/skills/meshwork/SKILL.md /meshwork . N open/)"
docs:
  - CLAUDE.md#hard-boundaries
status: done
created: 2026-12-06T14:04Z
---
SKILL.md's frontmatter `description:` is what a session reads to decide
whether to load the skill. Two of its triggers are wrong outside this repo:

- "a meshwork/ directory": `init` writes the store at `docs/meshwork/`.
- `a "meshwork — N open" digest`: `prime`'s first line opens with the
  repo's name, `<repo> — N open`, as `references/adopt.md` and
  `references/migrate.md` say. It reads `meshwork — …` only here.

Done: the description names `docs/meshwork/` and the `<repo> — N open`
digest, and the frontmatter still parses (`arch::skill_grants_every_verb`
reads it as YAML).

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
