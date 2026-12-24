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
status: doing
created: 2026-12-23T18:30Z
claimed-by: claude (b4885666-3c64-4d05-a27d-d6addf556a86)
---
Lint's `verify-no-runner`, a warning on a live task: its `run` asks for a platform no runner of
this clone is, so it cannot close here. `start` says the same where its red-check would have run.
`add --verify` and `set --verify` note it and write the task: another clone may have the runner.

## log
- 2026-12-23T18:30Z created
- 2026-12-23T23:03Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)

## comments
- 2026-12-24T00:05Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] Built at 058d734. Two things beyond the body:
  
  - A clone's `runners.toml` that is not whole refuses every `run`, so lint reports it once, on the file and in one line, and reports no task for it.
  - `verify_route::unroutable` ignores `MESHWORK_RUNNER`. Lint, `start`, `add` and `set` ask what the clone has, and one command's narrowing does not change that.
  
  `lint` classifies each live verify twice now, once in `lint_verify::check` and once in `no_runner`. Lint has no perf gate; fold the two if it ever gets one.
