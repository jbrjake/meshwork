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
status: done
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
- 2026-11-13T22:02Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:11Z doing→done — verify exit 0 @ c4fcc08+3

## comments
- 2026-11-13T22:11Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in c4fcc08.
  
  After the transition (and the docs line), `start <id>` lists the live tasks that name this one, or that it names, with no edge between them:
  
    named with no edge between them (2) — `dep add <id> --needs <that>` if this cannot run first, `set <id> --relates <that>` if it can:
      <id>  <title>  [<status>]
  
  Sorted by id, each task once whichever way the mention runs. None: nothing printed. `--json`: `unwired`. It never refuses, and a store that cannot be read lists nothing.
  
  One derivation: `lint_views::IMPLICIT_SQL` is the query `implicit-edge` already ran, with each end's status and title added to its select list. `implicit_edges` and the new `unwired_around` both read it, and the test checks the two surfaces name the same pairs (through `lint --explain implicit-edge`, since plain `lint` folds that code into a count).
  
  Cost: `start` registers the `mentions` and `facts` views after its write. Measured on this store (about 300 tasks): 0.5 s in the debug build, 0.2 s in release, for the query alone. The e2e suite went from about 22 s to about 35 s, most of it this, across every `start` the tests run. `start` has no perf gate and its red-check can build for minutes, so I left it; if it shows up in use, the list could move behind the first mention found in a cheaper pre-pass.
  
  Order of work, for the record: I wrote `unwired_around` before its test, then wrote the test and watched it fail before wiring the function into `start`.
