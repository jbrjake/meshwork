---
id: mw-6s5neqs
title: "Spawn a `run` through the runner that matches, and say where it ran"
parent: mw-9t3t1d0
needs: [mw-ny9ztnc, mw-60w3cx3]
category: core/verify
verify: run cargo test e2e::runner_
seq: 24
docs: [src/verify_exec.rs, src/cli/close.rs]
status: doing
created: 2026-12-23T18:30Z
relates: [mw-t7n1tnq, mw-8v57nrg]
claimed-by: claude (b4885666-3c64-4d05-a27d-d6addf556a86)
handoff: | # 2026-12-24T00:05Z claude (b4885666-3c64-4d05-a27d-d6addf556a86)
  The work is done and committed: the route at 79facfc, and mw-t7n1tnq's
  lint on top at 058d734.
  What is left is the close, which waits on a green
  `./verify_meshwork.sh`.
  
  Four whole runs and fourteen probes of §7 missed the perf budgets on
  2026-12-23, and every other
  section passed each time. The machine's load average was 40 to 67 from
  other sessions. It is not
  this code: `prime` at HEAD and at the installed v0.6.0 timed 954 ms and
  966 ms on this store, 21
  runs each, alternating. No budget was touched, and none should be.
  
  Run the gate. On exit 0, `close mw-6s5neqs` and `close mw-t7n1tnq`, and
  commit the store. Both
  tasks' comments of 2026-12-23 say what each settled.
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
- 2026-12-23T22:53Z handoff by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-23T22:54Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-24T00:05Z handoff by claude (b4885666-3c64-4d05-a27d-d6addf556a86)

## comments
- 2026-12-23T22:41Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] What the parse left for this task, read in the code at baa649a:
  
  - `Predicate::Run` carries `on: Option<verify_on::On>`, and `verify_exec::execute` refuses a `run` that has one (`no runner is matched to on=…`), spawning nothing. That arm is where the route goes, and `verify_dsl::run_on_is_refused_while_nothing_routes_it` is the test it replaces.
  - The clone's state is `docs/meshwork/.cache/`, where `trust.rs` keeps the approvals. An earlier handoff said the repo root.
  - A runner's `command` may lead with a relative path (`../homelab/scripts/lab`). `std::process::Command` does not promise what a relative program means once `current_dir` is set, so join it to the repo root before the spawn.
  - `all(run on=macos …, run on=linux …)` has to be refused before anything is spawned when either has no runner: choose a runner for every `run` first, then execute.
  - A `manifest=` path is confined by `verify_exec::confine_manifest` before the spawn. Keep that ahead of the route, so a runner is never handed a manifest the machine would refuse.
  - `tests/suite/arch.rs` lists every model module in `MODEL_MODULES`: a new `src/*.rs` goes on it, or the gate's test tier fails.
- 2026-12-24T00:05Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] Built at 79facfc. What the route settled that the body left open:
  
  - `describe` is read from the command's stdout alone, so a warning on stderr is never joined to the answer. It gets one minute, or the runner's `timeout` where that is shorter.
  - Every `run` of a verify is matched to a runner before any predicate is evaluated. One `run` with no runner refuses the whole `all(…)` with nothing spawned.
  - A pass off the machine prints `ran on <name> (<description>)` under the transition, for `close` and `verify`, and `--json` carries the same text as `ran`. The done line of a pass here is byte for byte what it was.
  - A `command` that leads with a relative path is joined to the repo root.
  
  Played by hand in a scratch store with the suite's stub as the box: a pass, a refusal for `on=windows`, a description that differs, a box that is down, `MESHWORK_RUNNER` naming no runner and naming one that does not satisfy, and a file that is not whole. Each said what DESIGN §12b says it should.
  
  Not proven: any of it against a real box. That is mw-jnqm5rs.
  
  One consequence for whoever writes a runner command: the env scrub leaves out `SSH_AUTH_SOCK`, so an ssh command cannot reach an agent and has to name a key file. The reference says so. Widening the scrub for runner commands is the director's call, and it was put to him in the session that built this.
