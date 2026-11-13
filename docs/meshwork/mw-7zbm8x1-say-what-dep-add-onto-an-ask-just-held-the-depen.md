---
id: mw-7zbm8x1
title: "Say what dep add onto an ask just held — the dependent now waits on another repo, and relates is the edge if it can run today"
category: capability/asks
seq: 510
verify: run cargo test dep_add_onto_ask_prints_what_it_held
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`dep add` prints the new `needs:` list and nothing about what just stopped being ready. Twice,
once at heat 3, an agent wired work onto an ask filed minutes earlier and stopped work that could
have run that day.

Done: when the target of `dep add <dependent> --needs <target>` is an open ask (`to:`), the output
adds one line — `<dependent>` now waits on an ask to `<repo>`, filed `<age>` ago; `relates` is the
edge if the work can run now. When the edge moves a `doing` task to blocked, the line says that
too. The edge is written either way: the line informs and does not refuse.

## log
- 2026-11-13T20:19Z created
