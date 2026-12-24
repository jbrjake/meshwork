---
id: mw-zdk2qs0
title: "Refuse a verify whose regex does not compile where it is authored — add, set --verify, add --batch, lint and start, not only close"
status: done
category: core/verify
answers: sazed#sa-3y4me09
verify: run cargo test regex_that_does_not_compile
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
seq: 10
created: 2026-12-24T00:56Z
---

sazed#sa-3y4me09: at v0.6.0 a `contains`/`lacks` verify whose regex does not compile is
accepted by `add`, `set --verify`, `add --batch` and `lint`, and `start`'s red-check counts the
compile error as an ordinary red. Only `close` refuses it. Such a verify can never go green, so
the task is filed, started and worked behind a gate that cannot open.

**What.** The parse step compiles the regex, with the builder the executor matches with, so
one function says what compiles. A pattern that does not compile is `Malformed`, and every
place that already refuses a malformed verify refuses this one: `add`, `add --dry-run`,
`add --batch`, `set --verify`, `start`, `close` and `verify`; `lint` reports
`verify-malformed`. The reason names the pattern and the regex crate's own error.

**Why at parse.** A pattern that does not compile is a verify that does not parse: the same
class as a pattern missing a delimiter, which the parser refuses today. Compiling is not
executing; the parser still reads no file and spawns nothing.

**Not in scope.** Legacy shell text: a `grep -E` pattern there is the shell's to read.

**Done when** `run cargo test regex_that_does_not_compile` passes: the parser test, and the
e2e that drives add, dry-run, batch, set, lint, start and close over one bad pattern.

## log
- 2026-12-24T00:56Z created
- 2026-12-24T00:56Z open→doing — claimed by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T01:04Z doing→done — verify exit 0 @ d792581+1

## comments
- 2026-12-24T01:04Z [claude (a1d6ae1b-c965-488d-898b-46d632d00495)] For sazed#sa-3y4me09, fixed at d792581 (the gate green on it); it ships in the release after v0.6.0.
  
  What changed: the parser compiles a `contains`/`lacks` pattern, through the function the executor matches with. A pattern that does not compile is now a verify that does not parse, so:
  
  - `add`, `add --dry-run`, `add --batch` and `set --verify` refuse it and write nothing: `verify … is keyword-led but does not parse (regex /a(b/ does not compile: unclosed group)`.
  - `start` refuses it (`cannot start <id>: …`) where it used to print `open→doing`. That is how it tells the two reds apart: a verify that is broken never reaches the red-check.
  - `lint` reports `verify-malformed` on a live task that already holds one, with the same reason. `close` and `verify` refuse as before.
  
  Checked on every registered store at HEAD: no live task holds a pattern that does not compile, so the upgrade shows sazed no new finding.
  
  Not covered: a legacy shell verify. A `grep -E` pattern there is the shell's to read.
