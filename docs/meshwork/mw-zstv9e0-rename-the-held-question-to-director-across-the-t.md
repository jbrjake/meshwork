---
id: mw-zstv9e0
title: "Rename the held question to director across the tool — block --director, director-question:, director_question, prime's block and footer, the lint code, the skill, FORMAT, DESIGN, REQUIREMENTS, CLAUDE.md and the README"
parent: mw-56veaf6
category: core/lifecycle
seq: 110
verify: "all(run cargo test director_question, contains FORMAT.md director-question, lacks README.md owner, lacks CLAUDE.md /[Oo]wner/, lacks .claude/skills/meshwork/SKILL.md /[Oo]wner/)"
docs: [docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal, FORMAT.md#task-file]
status: open
created: 2026-12-03T16:27Z
---
One change, one commit: the binary, its tests, the skill, FORMAT.md, DESIGN,
REQUIREMENTS, TRACE, CLAUDE.md and the README's four lines (39, 156, 265,
387; the README edit was asked for in session).

The surface:

- Flag: `block <id> --director "<question>"`. `--owner` goes; a project's
  skill and binary are pinned to one release, so nothing is left calling it.
- Key: writers write `director-question:`. Parsers read `owner-question:` as
  the same field for good, under FORMAT.md's versioning rule (new writers
  mint the new form, parsers accept the old one, no format bump: a reader
  that predates the key warns on it and still reads the task as blocked).
  A write that touches the field leaves only the new key on the file.
- Projection and JSON: `tasks.director_question`, `director_question` under
  `block`, `show` and `blocked`, `director_questions` under `prime`.
- Output: prime's block (`questions to put to the director …`) and footer
  (`director-scoped fields …`), `blocked`'s row label, the lines `block` and
  `reopen --answer` print, the default reason `a question for the director`,
  the log line `director answered` and the comment `director, asked "…"`.
- Lint: the code is `director-gate-in-prose`. Its phrase list, the
  `ruling-without-quote` phrases, the sign-off regex and the answered-line
  check match either word, because stores hold lines written with the old
  one and sessions will go on writing it for a while.
- Names inside follow: modules, fields, test names, TRACE rows.

Red first: rename the tests and their expectations, watch them fail, then
the code. `./scripts/check-readme-transcripts.sh` before the gate.

## log
- 2026-12-03T16:27Z created
