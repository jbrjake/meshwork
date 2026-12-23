---
id: mw-6s5neqs
title: "Spawn a `run` through the runner that matches, and say where it ran"
parent: mw-9t3t1d0
needs: [mw-ny9ztnc, mw-60w3cx3]
category: core/verify
verify: run cargo test e2e::runner_
seq: 24
docs: [src/verify_exec.rs, src/cli/close.rs]
status: open
created: 2026-12-23T18:30Z
---

`close`, `verify` and `start`'s red-check share the route. A runner's command is called two ways,
each from the repo root under the env scrub: `<command…> describe` prints the runner's description
in the spelling `on=` takes (`ubuntu-x86_64-24.04`), and `<command…> run <argv…>` runs the `run`'s
argv and exits as it did. Before a run on a runner other than `here`, the binary asks it to
describe itself and refuses when the answer differs from the clone's file, naming both. The run is
held to the runner's own timeout and judged by its exit and output as a local run is.

No runner satisfies: refused before anything is spawned, naming the need and each runner the clone
has. The runner fails, times out or cannot be spawned: the verify fails, and no other runner is
tried. A box that is down never becomes a build here.

A pass with a run off this machine says where in the log, each runner by name and description; a
pass that ran here alone keeps the bytes it has today, which the README pastes. The tests drive a
stub runner in `tests/bin/`. The skill gains a reference for what a runner command must do, which
is what homelab builds against.

## log
- 2026-12-23T18:30Z created
