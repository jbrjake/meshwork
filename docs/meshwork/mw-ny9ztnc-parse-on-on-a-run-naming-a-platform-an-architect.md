---
id: mw-ny9ztnc
title: "Parse `on=` on a `run`, naming a platform, an architecture and a version range"
parent: mw-9t3t1d0
needs: [mw-dq8tn07]
category: core/verify
verify: run cargo test verify_dsl::run_on
seq: 22
docs:
  - src/verify_dsl.rs
status: open
created: 2026-12-23T18:30Z
relates: [mw-60w3cx3, mw-v6z0rr0]
handoff: | # 2026-12-23T18:42Z claude (d79f758a-4727-4975-9363-262316184140)
  The contract is written: DESIGN §12b's **Runners** paragraph and
  MW-E6/E7, with TRACE rows
  `planned`. The director's three rulings of 2026-12-23 are quoted on
  mw-9t3t1d0 and in its
  comment. No code exists yet. This task and mw-60w3cx3 can go in either
  order; mw-v6z0rr0
  (`manifest=`) waits on neither.
  
  For this task:
  - `on=` sits between `run` and the tool, is read by the router and never
  reaches the argv
  `verify_exec::spawn_argv` spells.
  - The code still calls `cargo` a runner: `verify_dsl::RUNNERS`, and the
  refusals
  `unknown runner: …` and `… needs a subcommand`. A runner is now a
  place a `run` executes,
  so rename them to the tool here, the refusal text included.
  - TRACE names the tests to write: `verify_dsl::run_on_names_a_platform`
  and
  `verify_dsl::run_on_refuses_a_range_under_linux`. MW-E6's row also cites
  a test of
  mw-60w3cx3, so it flips to `done` with the later of the two.
  - `tests/suite/verify_dsl.rs` is 543 lines, past the 500 target: new
  tests want a file of
  their own. The golden corpus is `fixtures/verify-dsl/corpus.txt`.
  - The skill's verify block gains the token in the same commit, and smoke
  holds the root to
  8,192 bytes.
  
  For the tasks after it:
  - `verify_exec::spawn_capped` is the one spawn. A DSL `run`
  (`run_argv`), legacy shell
  (`cli/close.rs::run_shell`) and start's red-check all pass through it.
  Route above it, for
  `run` alone.
  - `verify_exec::KEPT_ENV` is the env scrub; `RUN_TIMEOUT` is 5 minutes
  and
  `MESHWORK_RUN_TIMEOUT` overrides it.
  - `cli/close.rs::head_anchor` writes ` @ <sha>+N` on the done line. The
  README pastes that
  line, so a pass that ran here keeps its bytes (gate §9).
  - `cli/close.rs` is 542 lines: the route goes in a module of its own.
  - `.cache/` at the repo root holds `trusted-verifies` and
  `session-ledger`; `runners.toml`
  sits beside them.
  - homelab builds its runner command against the skill reference that
  lands with the routing
  task. Their `docs/using.md` section is theirs to write.
---
`run on=<platform>[-<arch>[-<range>]] cargo test …`. The token is read by the router and never
reaches the spawned argv. Platform is `macos`, `windows`, `linux`, or a distribution's id. Arch is
`aarch64`, `x86_64` or `any`. A range is `N` (that version and its point releases), `N+` or `N..M`,
dotted numbers, with no `<` or `>`: the text stays free of shell metacharacters. `linux` with a
range is refused, because 24 means nothing across distributions. Malformed text is refused where
it is authored, as every keyword-led verify is. The golden corpus, the `--help` grammar and the
skill's verify block gain the token in the same commit.

## log
- 2026-12-23T18:30Z created
- 2026-12-23T18:42Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
