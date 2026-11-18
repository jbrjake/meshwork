---
id: mw-1nv22e6
title: "Re-cut the skill on measured use — the root teaches what most sessions run, a reference holds what fewer than half do, and a map row fires on an act"
status: done
category: skill
parent: mw-1z01ga4
discovered-from: mw-hdz77pd
verify: run cargo test skill_root_teaches_what_most_sessions_run
docs:
  - .claude/skills/meshwork/SKILL.md
  - scripts/survey/README.md
seq: 555
created: 2026-11-18T14:53Z
---

The skill's root was cut from its references on the author's judgment of what is daily. The owner asked, on 2026-11-18: "did you consider which things an agent is always going to have to review in a session vs which things are occasional? because if the broken up pages all have stuff they always need to read, it's no better than one big page."

Measured the same day with `scripts/survey` over the transcript archive: 619 sessions on the 0.5 line that ran at least one verb. Share of sessions using each at least once:

| always | most | often | occasional | rare |
|---|---|---|---|---|
| `show` 98% | `search` 66% | `add --batch` 40% | `verify` 23% | `lint --explain` 9% |
| `start` 88% | `asks` 60% | `add --relates` 40% | `show --comments` 21% | `add --answers` 9% |
| `close` 87% | `add --docs` 55% | `set --verify` 37% | `dep` 19% | `add --needs` 8% |
| `comment` 86% | `add --verify` 55% | `add --dry-run` 36% | `add --parent` 19% | `reopen` 8% |
| `set` 84% | `add --cat` 52% | `tree` 33% | `add --from` 18% | `blocked` 6% |
| `add` 83% | `add --body` 52% | `ready` 31% | `portfolio search` 18% | `drop` 5% |
| `lint` 77% | `add --seq` 51% | `why` 27% | `prime` (re-run) 17% | `block` 4% |
| `q` 76% | | `set --seq` 25% | `add --to` 13%, `portfolio q` 13% | `dep rm` 4% |
| `set --handoff` 74% | | | `attach` 12%, `spec` 12%, `cover` 11% | `stats` 0.3% |

Against that, the cut is wrong in three places and loose in two. `q` (76%), `lint` (77%) and `asks` (60%) are taught only in references, so most sessions would open three files to do what one page used to say; the root never tells a session to run `lint` at all. `add --cat` and `--seq`, used in half of all sessions, are a name on a map row. And two map rows fire in every session by their wording, whatever the session is doing: "`prime` shows an ask" is true wherever an inbox is standing, and "you `start` a task and the session has a checklist tool" is true of every task.

Done:

- The root teaches what most sessions run: every verb in the first two columns, with the flags there. A reference holds only what fewer than half of sessions use.
- A map row's trigger is an act the session is about to take, never a sight every session sees.
- The measured list is pinned by a test, with the date and the session count beside it, so the cut is data to update and not an impression to redo.
- The measurement can be run again: the script that produced the table lives with the survey.
- The root stays inside its budget with room for the lines the open case-study tasks owe it.

## log
- 2026-11-18T14:53Z created
- 2026-11-18T14:54Z open→doing — claimed by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
- 2026-11-18T14:59Z doing→done — verify exit 0 @ 345653a+10
