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
`close`, `verify` and `start`'s red-check share the route. The binary spawns the runner's command
with the `run`'s argv appended, from the repo root, under the env scrub and the runner's own
timeout, and judges its exit and output as it judges a local run. No runner satisfies: refused
before anything is spawned, naming the need and each runner the clone has. The runner fails,
times out or cannot be spawned: the verify fails, and no other runner is tried. A box that is down
never becomes a build here. A pass that ran on a runner other than `here` says so in the log,
with the runner's name and description; a local pass keeps the bytes it has today, which the
README pastes. The tests drive a stub runner in `tests/bin/`. The skill gains a reference for
what a runner command must do, which is what homelab builds against.

## log
- 2026-12-23T18:30Z created
