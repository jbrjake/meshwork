---
id: mw-rk17z29
title: "Name the linked docs at start — the count, and the show --docs call that prints them"
category: core/lifecycle
seq: 420
verify: run cargo test start_names_linked_docs
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#36-the-linked-documents-go-unread--and-the-feature-that-prints-them-is-invisible
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`show --docs` prints anchor-scoped excerpts of every document a task links. It ran once in 585
sessions, against some 4,000 `show` calls. `start` — the moment an agent commits to a task —
prints the red-check and the transition and nothing about links. The hottest "content not read"
incident in the study is a design task worked from its title, its linked design documents never
opened.

Done: `start <id>` on a task with `docs:` prints one line after the transition — the count and the
command, as in `docs: 3 linked — show <id> --docs prints them`. A task with no links prints
nothing more than now. `--json` carries the count.

Build the line. The excerpts stay behind `show --docs`.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:15Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:24Z doing→done — verify exit 0 @ 2ec9bc7+2

## comments
- 2026-11-13T21:24Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 0fd3daf. `start` prints `docs: N linked — show <id> --docs prints them` under its transition line (`prints it` for one link), nothing for a task with no links, and `--json` carries the count as `docs`. The line is built in cli::transition::transition, keyed on the verb, so block, drop and reopen are untouched.
  
  The excerpts stay behind `show --docs`, as the task says. Seen live on this store at the next `start`: "docs: 2 linked — show mw-b4753q0 --docs prints them".
