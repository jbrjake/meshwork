---
id: mw-7zbm8x1
title: "Say what dep add onto an ask just held — the dependent now waits on another repo, and relates is the edge if it can run today"
category: capability/asks
seq: 510
verify: run cargo test dep_add_onto_ask_prints_what_it_held
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show
status: done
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
- 2026-11-13T22:11Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:12Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:24Z handoff by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T23:05Z open→doing — claimed by claude (a0211ecd-998d-44d0-907b-363b26543281)
- 2026-11-13T23:10Z doing→done — verify exit 0 @ 3854d6a+2

## comments
- 2026-11-13T23:10Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] What landed.
  
  `dep add` onto a live ask of this store — a task carrying `to:`, open, doing or blocked — prints one more line under the success line:
  
      sa-38wd6se --needs sa-z1ecwc8 added (now: [sa-nmvpyqr, sa-z1ecwc8])
      sa-38wd6se now waits on an ask to governor, filed today — it is held out of ready until sa-z1ecwc8 is done; if the work can run now, relates is the edge: `dep rm sa-38wd6se sa-z1ecwc8`, then `set sa-38wd6se --relates sa-z1ecwc8`
  
  The age is `filed today`, `filed 1 day ago`, `filed N days ago`, or nothing when `created:` does not parse. The repo is the part of `to:` before any `#`. The edge is written before the line is computed, so the line cannot refuse. `--json` carries `ask` beside `now`: `{to, age_days, dependent}`, or null. `dep rm`, a target that is no ask, a `repo#id` target and an ask already closed print the one line they always did. `src/cli/dep.rs`, `Held`.
  
  Two readings of this task's text, both chosen here:
  
  - "When the edge moves a `doing` task to blocked, the line says that too." No edge moves a status — `dep add` writes one frontmatter line. For a dependent that is `doing` the line reads "it is doing and stays in hand, held until <ask> is done" in place of the clause about ready.
  - "It leaves ready" was the first wording and was dropped: a dependent with another unmet need was not in ready to begin with. "It is held out of ready until <ask> is done" is true either way.
  
  The line gives the two calls that turn the edge into `relates`, not only the word, because the edge is already written when the line prints and `relates` alone leaves it standing.
  
  Test: `e2e::dep_add_onto_ask_prints_what_it_held`, seen red on the missing second line before `Held` existed. It pins both wordings whole, the three age forms through `MESHWORK_TODAY`, the short form `dep add A B`, the `--json` object and its null, a `to: governor#go-…` ask, and the four calls that print nothing more.
  
  For the owner: the README pastes this call at its line 505 with an ask as the target. The line it pastes keeps its bytes and the replay is clean (18 fences, 45 commands). The transcript now omits the second line above. His to add or leave; nothing in README.md was touched.
  
  The skill is unchanged: no verb, flag or grant moved, and its asker's half already says when an ask blocks and when it is `relates`. This line is the binary saying the same thing at the call.
