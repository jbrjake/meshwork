---
id: mw-j4q02m1
title: Make q's help and hints true of the tables and views they name
parent: mw-2xxacs1
category: core/query
seq: 350
verify: run cargo test e2e::q_help_and_hints_hold
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: done
created: 2026-12-06T16:49Z
---
Finding 23, one reproduction. `q --help` says reached-for names such as `tasks.cat` and `edges.src` are answered, and `select *, cat from tasks` fails with `No field named cat` (the retry in `src/cli/query.rs:240-245` falls back to the first refusal). The hint in `src/cli/query_hints.rs` says `repo` is a column of the views, and `mentions`, `asks` and `clock` have none. The help says rows are strings directly above `--json`, where cells are typed.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:49Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:56Z doing→done — verify exit 0 @ a88f8c3+26
