---
id: mw-hf7txkg
title: "Make the runner tests fail on the six mutations that survive, and scrub MESHWORK_RUNNER from the harness"
parent: mw-vzd5c00
category: core/verify
seq: 60
verify: "all(run cargo test runner::fails_closed, run cargo test e2e::runner_garbage_is_refused, run cargo test e2e::runner_json_says_where_it_ran, contains tests/suite/e2e.rs MESHWORK_RUNNER)"
docs:
  - docs/DESIGN-meshwork.md#13-test-architecture--fixture-corpus-mw-j4j6
status: done
created: 2026-12-25T15:20Z
---

Six mutations of the runner route were applied together at 7b3db06 and the
whole suite stayed green (57 unit, 493 integration, `cargo test` exit 0):

1. src/verify_route.rs:233 — a box that prints no description returns `Down` in
   place of `Refused`. An ssh banner would then be passed over for the next
   runner, or for the machine. `e2e::runner_refuses_a_description_that_differs`
   has one candidate at that step, so both arms end in a failure that names it.
2. src/runner.rs:84 — `"macos" | "windows"` becomes `"macos"`: a Windows runner
   satisfies `on=linux`.
3. src/runner.rs:88 — `(Some(_), None) => false` becomes `true`: a machine with
   no readable version satisfies every ranged `on=`.
4. src/runner.rs:229 — an unreadable `runners.toml` reads as no runners, so the
   build lands on the machine.
5. src/cli/close.rs:322 and 6. src/cli/verify.rs:51 — the `ran` key of `--json`
   renamed. DESIGN §6 names the key, and no test reads it.

tests/suite/e2e_runner.rs:284 and :308 hold nothing: `err.contains(&upgraded) &&
err.contains(description)`, where `upgraded` is `description` with `.9` after it.

The harness does not scrub the variable the route reads. `meshwork()` in
tests/suite/e2e.rs clears `MESHWORK_TRUST`, `HOME`, `MESHWORK_PORTFOLIO` and
`MESHWORK_AUTHOR`, not `MESHWORK_RUNNER`, and the in-process `verify_dsl::` tests
read it from the test binary's environment (src/verify_route.rs:49). With
`MESHWORK_RUNNER=here` exported, `e2e::runner_routes_a_run` and
`verify_dsl::run_on_is_refused_where_no_runner_satisfies` fail on unchanged code.

**Done when** each mutation turns a test red (watch each one fail), the two
assertions assert the record's own description, and the suite is green with
`MESHWORK_RUNNER=here` exported. New tests: `runner::fails_closed_*` (2, 3, 4),
`e2e::runner_garbage_is_refused_*` (1, with a second runner that must not be
called), `e2e::runner_json_says_where_it_ran` (5, 6).

## log
- 2026-12-25T15:20Z created
- 2026-12-25T17:13Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:28Z doing→done — verify exit 0 @ bcc95fe+2

## comments
- 2026-12-25T17:28Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Each of the six mutations was applied again at 300749a and watched to fail a test, with every runner test that existed before staying green under it:
  
  1. garbage from `describe` read as down: `e2e::runner_garbage_is_refused_and_never_routed_around` (`Unexpected success` — the second box took the run). It names a second box that must not be asked, for a banner and for an empty answer.
  2. a Windows runner satisfying `on=linux`: `runner::fails_closed_on_linux_for_what_is_no_linux`.
  3. no version satisfying a range: `runner::fails_closed_on_a_range_for_a_machine_with_no_version`.
  4. an unreadable `runners.toml` read as no runners: `runner::fails_closed_on_a_file_that_cannot_be_read` (the file is a directory; the clone is a repository, so the refusal is the read's and not mw-9z78yv8's guard).
  5. and 6. the `ran` key renamed: `e2e::runner_json_says_where_it_ran`, failing at `verify` and at `close` in turn.
  
  The two assertions that held nothing now read each description from its own clause (`describes itself as <stated>,` and `record says <recorded> `). Checked: with the refusal printing the stated description in both places, the old pair passed and the new one fails.
  
  The variable. `meshwork()` scrubs `MESHWORK_RUNNER`, and the in-process `verify_dsl::` tests plan through `verify_exec::plan_held_to(root, preds, None)`, which reads no variable (`Plan::of` is `Plan::held_to` plus the read). The whole suite, 576 tests, is green with `MESHWORK_RUNNER=here` exported, and with `MESHWORK_RUNNER=nosuch`.
  
  The first run with it exported failed one test, written earlier this session: `e2e::runner_clock_an_interrupt_ends_what_the_run_started` builds its own command and inherited the variable. It scrubs it now. Eight other places in the suite build the binary's command without the helper (`format.rs`, `arch.rs`, `conformance.rs`, `perf.rs`, `e2e_sigpipe.rs`, `e2e_close_leaves.rs`, `e2e_demo.rs`, the plugin-upgrade shim); none routes a `run` with an `on=`, and all pass with either value exported. They are not scrubbed.
