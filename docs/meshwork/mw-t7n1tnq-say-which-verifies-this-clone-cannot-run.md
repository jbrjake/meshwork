---
id: mw-t7n1tnq
title: Say which verifies this clone cannot run
parent: mw-9t3t1d0
needs: [mw-ny9ztnc, mw-60w3cx3]
category: core/verify
verify: run cargo test lint::verify_no_runner
seq: 25
docs:
  - src/lint_verify.rs
status: open
created: 2026-12-23T18:30Z
---
Lint's `verify-no-runner`, a warning on a live task: its `run` asks for a platform no runner of
this clone is, so it cannot close here. `start` says the same where its red-check would have run.
`add --verify` and `set --verify` note it and write the task: another clone may have the runner.

## log
- 2026-12-23T18:30Z created
