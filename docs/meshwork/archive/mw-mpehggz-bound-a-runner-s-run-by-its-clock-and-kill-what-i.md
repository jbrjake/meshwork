---
id: mw-mpehggz
title: "Bound a runner's run by its clock and kill what it started — a held pipe outlasts the timeout, and a timeout orphans the wrapper's child"
parent: mw-vzd5c00
category: core/verify
seq: 30
verify: run cargo test e2e::runner_clock
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: done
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
- 2026-12-25T16:46Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T16:58Z doing→done — verify exit 0 @ 9f59875+1

## comments
- 2026-12-25T16:58Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built in a module of its own, `src/supervise.rs`, which every spawn of a verify goes through (a `run` here, a runner's `describe` and `run`, legacy shell). DESIGN §12b has it in the DSL paragraph, after the output cap.
  
  **The held pipe.** The body asks that the clock bound the drain. Built stronger: the run is over when the spawned process exits, and the verb returns then. Waiting out the clock would have made every close through an ssh `ControlPersist` master take the runner's whole `timeout`. The pipes are read without blocking, and the status is asked before they are read, so everything the run wrote before it exited is taken; a process left holding a pipe is neither waited on nor killed. Re-run before the fix: the close with the stub's `linger` of 20 s returned after 20 s; after it, at once.
  
  **The timeout.** A run starts in a process group of its own and the timeout kills the group. Re-run before: the stub's child outlived the timeout.
  
  **A consequence, handled here.** A group of its own does not get the terminal's Ctrl-C, so without more an interrupted `close` would have left the build running where today it dies. The binary now passes SIGINT, SIGTERM and SIGHUP on to the group before dying of the signal. This also ends the run when a harness kills a `close` it gave up on, which no release did: `kill -INT` on the binary left the stub's child running before this change.
  
  Two things a runner command's author should know are in `references/runners.md`: print before exiting, and the command has no terminal to prompt on (a background group that reads the terminal is stopped, and then the clock ends it). What a run started on the box is still the command's to end.
  
  Off Unix nothing changes: the code that was there is in the module's other arm. It type-checks in a scratch crate on macOS and has not been compiled for Windows.
  
  Mutation-tested: each of the two group kills weakened to a kill of the one process fails its test (`runner_clock_ends_what_the_run_started`, `runner_clock_an_interrupt_ends_what_the_run_started`). Not mutation-testable here: the order of the status check and the pipe read. Reversed, a run that writes and exits between the two would lose its last output, and no stub can place itself in that window.
