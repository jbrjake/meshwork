---
id: mw-gdfn9bf
title: "Say at start when the red-check ran nothing — a runner that is down, refused or mute reads as a verify seen red"
parent: mw-vzd5c00
category: core/lifecycle
seq: 50
verify: run cargo test e2e::start_says_when_the_red_check_ran_nothing
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: open
created: 2026-12-25T15:20Z
---
`start`'s red-check takes every `Err` of `verify_exec::execute` as a verify seen
red (src/cli/red_check.rs:59-62: `Err(e) if e.contains("timeout after")`, then
`Err(_) => {}`). With runners there is a class of error in which nothing ran,
and each one starts the task in silence or with the wrong advice. On a stub
runner, where `verify` refuses loudly every time:
- the only runner that satisfies is down: `start` prints `note: box is down (…)
  — passed over for a runner that is up`, then `open→doing`. No runner was up;
  the note (src/verify_route.rs:165) is written before that is known.
- the runner describes itself as another version than the clone's record:
  `start` prints only the `red-checking` line. `verify` says `box describes
  itself as macos-aarch64-28.0, and this clone's record says macos-aarch64-27.2`.
- `describe` never answers: `warning: red-check: … did not finish within 2s —
  close will run it in full; scope it (a test filter, a package) so it runs
  fast`. The verify never started; the substring matched the describe's timeout.
- `MESHWORK_RUNNER` names no runner of the clone: silent.

`announce` and `timed_out` print `run_timeout()`, never the runner's own
`timeout`.

**Done when** a red-check that ran nothing says so in the words `verify` uses,
only a run that started and failed is read as red, and the down note says what
happened. `e2e::start_says_when_the_red_check_ran_nothing` holds the four cases.

## log
- 2026-12-25T15:20Z created
