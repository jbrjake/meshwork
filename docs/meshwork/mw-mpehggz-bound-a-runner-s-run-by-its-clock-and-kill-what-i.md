---
id: mw-mpehggz
title: "Bound a runner's run by its clock and kill what it started — a held pipe outlasts the timeout, and a timeout orphans the wrapper's child"
parent: mw-vzd5c00
category: core/verify
seq: 30
verify: run cargo test e2e::runner_clock
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: open
created: 2026-12-25T15:20Z
---
A runner's `timeout` and the run's wall clock bound only the direct child
(src/verify_exec.rs:406-422). The clock loop ends when that child exits, then
the two drain threads are joined with no bound, so any descendant still holding
the pipe keeps the verb waiting; and on a timeout `child.kill()` reaches the
direct child only, though the doc above it says "never orphaned".

Measured with a stub runner whose record says `timeout = 2`:
- its `run` prints a pass, exits 0 at once and leaves `sleep 20` holding stdout:
  `verify exit 0`, `ran on box`, after 20 s. With an ssh `ControlPersist` master
  or a build daemon in that place the verb does not return.
- its `run` is a wrapper waiting on a child `sleep 30`: `timeout after 2s` at
  2 s, and the child is still running, reparented to pid 1. A remote build
  carries on after the close was refused.

The join and the one-process kill are older than v0.6.0. Runners are what put
wrapper scripts and ssh under them, which is the shape `references/runners.md`
teaches.

**Done when** the clock bounds the whole verb, the drain included, and a timeout
kills the process group the runner started. `e2e::runner_clock_*` holds both
with the stub in `tests/bin/runner`, which needs a mode that lingers and one
that wraps.

## log
- 2026-12-25T15:20Z created
