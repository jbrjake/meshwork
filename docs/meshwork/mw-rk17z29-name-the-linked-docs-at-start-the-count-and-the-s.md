---
id: mw-rk17z29
title: "Name the linked docs at start — the count, and the show --docs call that prints them"
category: core/lifecycle
seq: 420
verify: run cargo test start_names_linked_docs
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#36-the-linked-documents-go-unread--and-the-feature-that-prints-them-is-invisible
status: open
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
