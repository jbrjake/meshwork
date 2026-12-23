---
id: mw-dq8tn07
title: "Write runners and `on=` into REQUIREMENTS and DESIGN, with their TRACE rows"
parent: mw-9t3t1d0
category: core/verify
verify: "all(contains docs/REQUIREMENTS-meshwork.md MW-E6, contains docs/REQUIREMENTS-meshwork.md MW-E7, contains docs/DESIGN-meshwork.md /^\\*\\*Runners/, contains docs/TRACE.md MW-E7)"
seq: 21
docs: [docs/DESIGN-meshwork.md#12b-trust-boundary, docs/REQUIREMENTS-meshwork.md]
status: open
created: 2026-12-23T18:30Z
handoff: | # 2026-12-23T18:32Z claude (d79f758a-4727-4975-9363-262316184140)
  The tree under mw-9t3t1d0 is filed on the director's ruling of
  2026-12-23, quoted in its body.
  Nothing is written but the tasks. This task is first: the contract in
  REQUIREMENTS and DESIGN.
  Then the grammar and the descriptions in either order, then the routing
  and the lint:
  `tree mw-9t3t1d0` lists them.
  
  Read in the code on 2026-12-23:
  - `verify_exec::spawn_capped` is the one spawn. A DSL `run`
  (`run_argv`), legacy shell
  (`cli/close.rs::run_shell`) and start's red-check all pass through it.
  Route above it, for
  `run` alone; shell stays here.
  - `verify_exec::KEPT_ENV` is the env scrub. `RUN_TIMEOUT` is 5 minutes
  and
  `MESHWORK_RUN_TIMEOUT` overrides it.
  - `verify_dsl::RUNNERS` is the per-runner grammar, and
  `verify_exec::spawn_argv` the one place
  author text becomes a flag. `on=` is consumed before it.
  - `cli/close.rs::head_anchor` writes ` @ <sha>+N` on the done line. The
  README pastes that
  line, so a local pass keeps its bytes (gate §9).
  - `cli/close.rs` is 542 lines: the route goes in a module of its own.
  - `.cache/` at the repo root holds `trusted-verifies` and
  `session-ledger`; `runners.toml`
  sits beside them.
  - The release targets are macOS aarch64, Linux aarch64 and x86_64, and
  Windows x86_64: `here`
  describes itself on each. Where a version cannot be read, a range
  against it refuses.
  - ssh hands its arguments to the remote shell as one string. The DSL's
  character classes keep
  a `run`'s argv safe there; the runner reference still tells a runner to
  quote.
  
  Put to the director in session on 2026-12-23 with these recommendations,
  and unanswered when
  this was written. One still unanswered is `block --director`, never a
  pick:
  1. A `run` with no `on=` closes on the first runner the clone lists, so
  Mac-bound work must
  say `on=macos`. The other way is a store default in config.toml.
  Recommended: no default.
  2. A runner's description is declared, so a box upgraded under it closes
  work as the old
  version. The fix is a describe call the runner answers, refused on a
  mismatch.
  Recommended: in the first cut, since a setting that can fail to hold in
  silence is a
  defect; it adds one call to what a runner program must answer.
  3. 176 of sazed's 207 shell verifies of the 30 days to 2026-12-23 carry
  `--manifest-path`,
  which the grammar cannot spell, so they will not route. Recommended: a
  `manifest=` token,
  filed under mw-9t3t1d0.
---
The contract before the code. MW-E6 is the platform a `run` asks for; MW-E7 is the clone's runners
and the routing. DESIGN §12b gains a `**Runners` paragraph: the grammar of `on=`, the runner file
and why it is per-clone state (a merged file must never send source to a host), the order, the
refusals, what the binary spawns and reads, and that it still opens no socket. §6's `close`,
`verify`, `start` and `lint` rows say what changes. TRACE carries the rows as `planned`.

State the holes there too: a description is declared, so a box upgraded under a stale one closes
work as the old version; a `run` with no `on=` closes on whatever runner the clone lists first.

## log
- 2026-12-23T18:30Z created
- 2026-12-23T18:31Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:31Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:32Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
