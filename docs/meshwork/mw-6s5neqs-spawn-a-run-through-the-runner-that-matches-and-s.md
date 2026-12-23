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
relates: [mw-t7n1tnq, mw-8v57nrg]
handoff: | # 2026-12-23T22:53Z claude (b4885666-3c64-4d05-a27d-d6addf556a86)
  The parse and the model are in, and nothing spawns through a runner yet.
  Read this task's
  comment of 2026-12-23 first: it lists what the parse left here.
  
  **What exists (HEAD 2a8f630).**
  - `verify_on::On` is the parsed `on=`: `platform`, `arch`, `range`.
  `Range::takes` and
  `Version::leads` judge a version.
  - `runner::load(root)` returns the clone's runners in the order a `run`
  tries them, `here` last,
  and refuses a file that is not whole. `runner::choose(&runners, on,
  only)` picks one or returns
  the refusal that names the need and every runner. `runner::ONLY_ENV` is
  `MESHWORK_RUNNER`;
  nothing reads the variable yet. `Description::parse` reads what
  `describe` prints (trim the
  newline first), and its `Display` is the text to compare against the
  file's record.
  - `Predicate::Run { argv, on }`. In `verify_exec::execute` the `on:
  Some` arm refuses and the
  `on: None` arm runs here as it always has. So a `run` with no `on=`
  ignores `runners.toml`
  today: the route has to send it to the first runner the file lists (the
  director's ruling 1 on
  mw-9t3t1d0).
  
  **The shape I would build.**
  - A module of its own, `src/verify_route.rs`, on `MODEL_MODULES` in
  `tests/suite/arch.rs`:
  `verify_exec.rs` is 410 lines and `cli/close.rs` 542.
  - `execute` chooses a runner for every `run` before it evaluates any
  predicate, so
  `all(run on=macos …, run on=linux …)` is refused with nothing
  spawned when one has no runner.
  - For a runner other than `here`: spawn `<command…> describe` and then
  `<command…> run <argv…>`
  through `verify_exec::spawn_capped`, which already pins the cwd and
  scrubs the env. Join a
  relative `command[0]` to the root first. The argv is `spawn_argv(argv)`.
  The clock is the
  runner's `timeout`, or `run_timeout()`. The verdict is
  `require_non_vacuous` on the output, as
  here.
  - `execute` returns where each `run` ran. `cli/close.rs::Verdict` is
  `Result<(), (String,
  String)>` and has three readers: `close` (the done line),
  `cli/verify.rs`, and
  `cli/red_check.rs`, which treats every `Err` as red.
  - The done line is `{today} {from}→done — verify exit
  0{head_anchor}` in `close::run`. A pass
  with a `run` off the machine appends ` on <name> (<description>)`, each
  runner in order. A pass
  here alone keeps its bytes: README.md line 71 pastes one, and
  `./scripts/check-readme-transcripts.sh` holds it.
  - The stub runner goes in `tests/bin/` beside `gh` and `curl`. The
  child's env is scrubbed to
  PATH, HOME, CARGO_HOME and TMPDIR, so the stub takes its orders from its
  own arguments in
  `runners.toml` (a state directory, a description) and from files in that
  directory, never from
  the environment.
  
  **Tests TRACE already names for MW-E7.** `e2e::runner_routes_a_run`,
  `e2e::runner_refuses_when_none_satisfies`,
  `e2e::runner_refuses_a_description_that_differs`,
  `e2e::runner_down_never_builds_here`. `lint::verify_no_runner` is
  mw-t7n1tnq's. MW-E6's row has
  all three of its tests and stays `planned`: no `run` that carries `on=`
  can pass until this lands,
  so flip E6 and E7 together here.
  
  **Lands in the same commit.** A skill reference for what a runner
  command must do and what
  `runners.toml` holds, with its map row
  (`arch_skill::skill_map_routes_every_reference`); homelab
  builds `lab box verify` against it. CLAUDE.md's line for the stub and
  for the clone's file.
  DESIGN §6 rows for `close` and `verify` if their output changes.
  
  **After it.** mw-jnqm5rs plays the route against a dev box on halo. It
  waits on mw-8v57nrg: the
  director wants the box at 8 GiB and a dev box is 16, 32 or 64. Put that
  to him before opening
  one.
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

## comments
- 2026-12-23T22:41Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] What the parse left for this task, read in the code at baa649a:
  
  - `Predicate::Run` carries `on: Option<verify_on::On>`, and `verify_exec::execute` refuses a `run` that has one (`no runner is matched to on=…`), spawning nothing. That arm is where the route goes, and `verify_dsl::run_on_is_refused_while_nothing_routes_it` is the test it replaces.
  - The clone's state is `docs/meshwork/.cache/`, where `trust.rs` keeps the approvals. An earlier handoff said the repo root.
  - A runner's `command` may lead with a relative path (`../homelab/scripts/lab`). `std::process::Command` does not promise what a relative program means once `current_dir` is set, so join it to the repo root before the spawn.
  - `all(run on=macos …, run on=linux …)` has to be refused before anything is spawned when either has no runner: choose a runner for every `run` first, then execute.
  - A `manifest=` path is confined by `verify_exec::confine_manifest` before the spawn. Keep that ahead of the route, so a runner is never handed a manifest the machine would refuse.
  - `tests/suite/arch.rs` lists every model module in `MODEL_MODULES`: a new `src/*.rs` goes on it, or the gate's test tier fails.
