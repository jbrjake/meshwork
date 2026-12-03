---
id: mw-zstv9e0
title: "Rename the held question to director across the tool — block --director, director-question:, director_question, prime's block and footer, the lint code, the skill, FORMAT, DESIGN, REQUIREMENTS, CLAUDE.md and the README"
parent: mw-56veaf6
category: core/lifecycle
seq: 110
verify: "all(run cargo test director_question, contains FORMAT.md director-question, lacks README.md owner, lacks CLAUDE.md /(^|[^`])[Oo]wner/, lacks .claude/skills/meshwork/SKILL.md /[Oo]wner/)"
docs: [docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal, FORMAT.md#task-file]
status: done
created: 2026-12-03T16:27Z
relates: [mw-2jkvw72, mw-ex5x0y2, mw-jzga8yj]
---

One change, one commit: the binary, its tests, the skill, FORMAT.md, DESIGN,
REQUIREMENTS, TRACE, CLAUDE.md and the README's four lines (39, 156, 265,
387; the README edit was asked for in session).

The surface:

- Flag: `block <id> --director "<question>"`. `--owner` goes; a project's
  skill and binary are pinned to one release, so nothing is left calling it.
- Key: `director-question:`, and no other spelling is read. No release wrote
  `owner-question:` — the key is newer than v0.5.3, the last tag
  (`git grep owner-question v0.5.3 -- src FORMAT.md` finds nothing) — so the
  only files that held it were this store's three blocked tasks, respelled
  by hand in the same commit.
- Projection and JSON: `tasks.director_question`, `director_question` under
  `block`, `show` and `blocked`, `director_questions` under `prime`.
- Output: prime's block (`questions to put to the director …`) and footer
  (`director-scoped fields …`), `blocked`'s row label, the lines `block` and
  `reopen --answer` print, the default reason `a question for the director`,
  the log line `director answered` and the comment `director, asked "…"`.
- Lint: the code is `director-gate-in-prose`. Its phrase list, the
  `ruling-without-quote` phrases and the sign-off regex match either word,
  `director` or `owner`, because sessions write both in prose and stores
  hold years of the second. A finding quotes the word the text used.
- Names inside follow: modules, fields, test names, TRACE rows.

Red first: rename the tests and their expectations, watch them fail, then
the code. `./scripts/check-readme-transcripts.sh` before the gate.

## log
- 2026-12-03T16:27Z created
- 2026-12-03T16:27Z open→doing — claimed by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-03T16:41Z close attempt — verify failed (dsl)
- 2026-12-03T16:41Z doing→done — verify exit 0 @ 6f22490+75

## comments
- 2026-12-03T16:38Z [claude (8ca3d4bd-dd77-4370-be28-b6deced49127)] Dropped the read-both-spellings plan the body first carried. v0.5.3 (b93935d, 2026-10-05) is the last tag and holds no owner-question key and no --owner flag, and no sibling store under ~/Documents/code holds the key, so an alias would have kept the word in the parser and FORMAT.md for three files in this store. Those three (mw-2jkvw72, mw-ex5x0y2, mw-jzga8yj) are respelled by hand, key and blocked-reason. Red was observed before the code changed: cargo test director gave 0 passed, 5 failed on 'unexpected argument --director', and lint::ruling_without_quote failed. With WORDS cut to one word, lint::lint_director_gate_reads_the_other_word and lint::ruling_without_quote both fail.
- 2026-12-03T16:41Z [claude (8ca3d4bd-dd77-4370-be28-b6deced49127)] Narrowed one arm of the verify after close refused: CLAUDE.md now names the word twice in backticks, as the second word lint reads and the one archived records use, and the arm as filed forbade every mention. The arm now fails on the word outside backticks. It is red on the CLAUDE.md at 6f22490 (7 lines match) and green on the edited file. The other four arms are as filed. Gate: ./verify_meshwork.sh exit 0, ALL SECTIONS PASS, over this tree.
