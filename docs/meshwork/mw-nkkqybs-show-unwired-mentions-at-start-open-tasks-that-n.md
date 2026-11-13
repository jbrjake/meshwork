---
id: mw-nkkqybs
title: "Show unwired mentions at start — open tasks that name this one, or that it names, with no edge between them"
category: core/lifecycle
seq: 500
relates: [mw-rk17z29]
verify: run cargo test start_shows_unwired_mentions
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#37-missing-edges--it-should-not-have-been-possible
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
A long run was launched while an open task that would invalidate its result sat in the same tree,
linked by a shared parent and by prose and by no `needs:` edge; every run task read as ready.
`lint`'s `implicit-edge` knew. It is not shown at `start`, where it would have mattered. Missing
edges are few in the study — 8 incidents — and 6 of them are heat 3.

Done: after the transition, `start <id>` lists the open tasks that mention this one, or that it
mentions, with no edge between them — id, status and title, one line each — under a line that
says what to do with them: `dep add <id> --needs <that>` if this cannot run first,
`set <id> --relates <that>` if it can. No such tasks, no block. `start` never refuses on it.

One derivation, two surfaces: the rows are the ones `implicit-edge` reports.

## log
- 2026-11-13T20:19Z created
