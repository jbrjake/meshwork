---
id: mw-hdz77pd
title: "Restructure the skill for progressive disclosure — SKILL.md is the rules, the daily loop and a map, and every other verb's detail is one named reference away"
status: done
category: skill
parent: mw-1z01ga4
discovered-from: mw-t7j0yct
verify: run cargo test skill_map_routes_every_reference
docs:
  - .claude/skills/meshwork/SKILL.md
  - CLAUDE.md#hard-boundaries
seq: 545
created: 2026-11-18T14:21Z
---

SKILL.md's body sits at 8,190 of its 8,192-byte budget, and each open case-study task owes it a line: `block --owner` and `reopen --answer`, `lint --fix <id>` and `--session`, the `children done` verify arm, the upstream-closures line. Asked on 2026-11-18 which one section should move to `references/` to make the room, the owner answered:

"it sounds like you need to do a much better job structuring the skill.md? moving a single section out is going to lead to it not being read. you should have already used progressive disclosure to structure this so agents understand the root doesn't have all the content and they need to drill down. it is impossible to me that a simple todo app needs a skill so large that it can't fit in 8k. you are almost certainly being too verbose."

The body today teaches every verb at full depth in one page: batch authoring, the ask lifecycle, the union verbs, SQL and the verify shapes sit beside the six calls a session makes every time. A reference file is named in passing, in prose, with nothing that says the page above it is incomplete.

Done:

- SKILL.md is the rules, the daily loop and a map. It says, before anything else, that it is not the whole skill and that a row of the map is read before the first call of that kind.
- The map is a table: a situation an agent can recognise, the file to read, the verbs taught there. Every file under `references/` is on a row of it, and every verb the binary has is named on the page, so `arch::skill_names_every_verb_and_flag` holds unchanged.
- Each reference opens by saying when to read it.
- Authoring detail, the ask lifecycle with the sibling and union verbs, and the query verbs each have a reference of their own. Nothing the body taught is dropped: a sentence leaves the root only for the file its map row names.
- The root is written tighter, and lands with room for the lines the open tasks owe it. No budget moves.
- CLAUDE.md's line on the skill says what the root is.

## log
- 2026-11-18T14:21Z created
- 2026-11-18T14:21Z open→doing — claimed by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
- 2026-11-18T14:31Z doing→done — verify exit 0 @ c2d7be9+14
