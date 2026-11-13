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
  Next child of mw-1z01ga4 by seq. Twelve of its 21 are closed; nine
  remain, this one first. The umbrella's last comment has a note on each
  of the eight after it — read that before taking the second one,
  because seven of them start with a question for the owner.
  
  This task: when `dep add <a> <b>` (src/cli/dep.rs, `run`) lands on a
  target that is a live local task carrying `to:`, print one more line
  under the success line: `<a>` now waits on an ask to `<repo>`, filed
  `<age>` ago; `relates` is the edge if the work can run now. Nothing
  written yet, no test yet. The target's task is one
  `crate::archive::locate(&tasks_dir, target)` + `parse()` away; age is
  `crate::clock::days_between(created, &crate::clock::today())`. The
  body's second clause ("when the edge moves a doing task to blocked") has
  no status change behind it — `dep add` never moves status — so read
  it as: when `<a>` is doing, say it stays in hand and is no longer ready
  work. Add `--json` keys beside `now`. Test name is in the verify; put it
  in tests/suite/e2e_typed_forms.rs or a new part-file listed in
  tests/suite/e2e.rs.
  
  Rules this session paid for, which the rest of the umbrella needs:
  - A line the README pastes keeps its bytes. Gate §9 replays README.md
  and the README is the owner's. New output goes on new lines; the replay
  tolerates lines a transcript omits.
  `./scripts/check-readme-transcripts.sh` is the seconds-long check —
  run it before the gate whenever a verb's output changes. CLAUDE.md has
  the rule.
  - `start` first, then the red test, then the code. Twice this session
  the code came first and start's red-check had nothing to see.
  - Gate runs take about five minutes and block edits to src/, tests/,
  docs/meshwork/ and SKILL.md. Commit a task's code once fmt, clippy and
  `cargo test` pass, build the next small task, then run one gate over
  both and close both. Read `gate exit=` from the log, never the
  background task's exit code.
  - SKILL.md's body is at 8,166 of 8,192 bytes.
  `arch::skill_names_every_verb_and_flag` needs each verb name unbroken by
  a line wrap.
  - src/cli/transition.rs is 511 lines and the drop task adds to it. Split
  before it nears 750.
  - A handoff or comment that names a task with no edge to it is an
  `implicit-edge` warning. Notes about sibling tasks go on the umbrella,
  where every child has an edge.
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
