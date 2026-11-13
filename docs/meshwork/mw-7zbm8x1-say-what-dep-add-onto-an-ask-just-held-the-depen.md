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
handoff: |
  When `dep add <a> <b>` (src/cli/dep.rs, `run`) lands on a target that is
  a live local task carrying `to:`, print one more line under the success
  line: `<a>` now waits on an ask to `<repo>`, filed `<age>` ago;
  `relates` is the edge if the work can run now. Nothing written yet, no
  test yet. The target's task is one `crate::archive::locate(&tasks_dir,
  target)` + `parse()` away; age is `crate::clock::days_between(created,
  &crate::clock::today())`. The body's second clause ("when the edge moves
  a doing task to blocked") has no status change behind it — `dep add`
  never moves status — so read it as: when `<a>` is doing, say it stays
  in hand and is no longer ready work. Add `--json` keys beside `now`.
  Test name is in the verify; put it in tests/suite/e2e_typed_forms.rs or
  a new part-file listed in tests/suite/e2e.rs.
  
  The README pastes this command's output (`sa-38wd6se --needs sa-z1ecwc8
  added (now: […])`) with an ask as the target, so the new line will be
  one the README omits: keep the existing line's bytes, and report the
  omission to the owner.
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
- 2026-11-13T22:11Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:12Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:24Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
