---
id: mw-gdfn9bf
title: "Say at start when the red-check ran nothing — a runner that is down, refused or mute reads as a verify seen red"
parent: mw-vzd5c00
category: core/lifecycle
seq: 50
verify: run cargo test e2e::start_says_when_the_red_check_ran_nothing
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: done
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
- 2026-12-25T17:02Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:12Z doing→done — verify exit 0 @ 0fec179+3

## comments
- 2026-12-25T17:12Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built as filed, on a type in place of the substring match: `verify_route::Stopped` is `Unrun`, `TimedOut` (with the clock it passed) or `Failed`, and `start` reads each differently. `close` and `verify` print the same words as before; `verify_exec::execute` is now `plan` then `execute_planned`, and `start` calls the two so it can announce the plan's clock.
  
  The body's four cases, as `start` now says them (stub runner, each re-run silent or wrong before the fix):
  
  - the only runner that satisfies is down: `note: red-check ran nothing for <id> — run on=… cargo test a::: no runner that satisfies it is up — sierra: exit status: 255; … — nothing was run`. No "passed over" note.
  - a description that differs: `… ran nothing … sierra describes itself as …, and this clone's record says …`.
  - `describe` never answers: `… ran nothing … sierra: timeout after 1s`, and no advice to scope the verify.
  - `MESHWORK_RUNNER` names no runner: `… ran nothing … MESHWORK_RUNNER=nosuch names no runner of this clone`.
  
  Also from the body: the announce line and the timed-out warning give the runner's own `timeout` (`up to 1s`, `did not finish within 1s`).
  
  The down note changed for every verb, not only `start`: `sierra is down (…) — passed over for tango` names the runner it is passed over for, and with no next there is no note. `close` and `verify` end such a run on the refusal that names each runner and why, which they already printed.
  
  Two more that came with the type: a manifest refused at plan time (mw-zfmkg83's link case) and a command that could not be spawned are `Unrun`, so `start` says so for both.
  
  Mutation-tested, one test per case so each is attributable: a silent `Unrun`; a silent plan refusal; the announce and the warning given the wall clock; a failed run read as `Unrun`; the note printed with nothing to pass over for. Each failed the case it belongs to and no other.
