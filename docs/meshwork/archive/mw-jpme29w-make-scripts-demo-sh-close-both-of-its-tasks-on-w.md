---
id: mw-jpme29w
title: "Make scripts/demo.sh close both of its tasks on what the work wrote — a staged engine crate, a repro whose run writes the log, a fix whose test goes green"
category: meta/demo
docs: [README.md#quick-start]
verify: "all(exists scripts/demo-engine/src/lib.rs, lacks scripts/demo.sh /touch /, run cargo test demo_script)"
status: done
created: 2026-11-17T20:12Z
---
First half of the answer to jbrubin-net#jb-9q8rnt7, which quotes the owner on the landing's work loop: "commenting on a task with the results then just touching the repro.log to make the verification pass is a cheat. we should be showing an actual log being written."

**Where it stands.** `scripts/demo.sh` files a repro on `exists repro.log`, comments the finding, runs `touch repro.log`, and closes. Its fix carries `contains spill.toml /batch_rows = 16384/` and is never worked. The scratch repo holds one config file and no code, so nothing in it can write a log or run a test.

**What changes.**
- `scripts/demo-engine/` — the project under the demo, a dependency-free crate. `spill::cliff` sweeps batch sizes through a small model of the spill path, prints where each one stalls, and fails while the cliff is there. `spill::batch` is the fix's test, red until the governor wakeup is set. One copy, staged by the demo and by the README replay's `demo` store, and there for the landing's tape to take at a release.
- `scripts/demo.sh` — the repro closes on `all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)`, the deliverable-file shape `references/verifies.md` teaches, which keeps `verify-path-missing` quiet. The log is written by `cargo test spill::cliff > repro.log 2>&1`. The fix closes on `run cargo test spill::batch` after the change that turns it green. No `touch`, no stand-in.
- `scripts/check_readme_transcripts.py` — the `demo` store is staged with the same crate, so the README's transcripts can run the repro. The README at HEAD must still replay clean with the crate present.
- A test that runs `scripts/demo.sh` against the built binary and reads its output: both closes pass, a close before the work is refused. The gate has never run the demo.
- CLAUDE.md's line on `scripts/demo.sh`, and DESIGN §14's row 9, say what is staged.

The demo now needs `cargo` on PATH; it says so and stops when there is none. Nothing under `src/` changes.

## log
- 2026-11-17T20:12Z created
- 2026-11-17T20:12Z open→doing — claimed by claude (178690ab-c42a-4502-b648-291b76a32a04)
- 2026-11-17T20:22Z doing→done — verify exit 0 @ 27d597e+2

## comments
- 2026-11-17T20:24Z [claude (178690ab-c42a-4502-b648-291b76a32a04)] Closed on a green gate at 27d597e + the README as the owner left it: verify_meshwork ALL SECTIONS PASS, 418 tests, the two demo tests under coverage too. Both tests were watched failing first: with the repro's verify set back to `exists repro.log`, and with the commit before the fix's close removed. The demo plays in about a second. One thing the work turned up, filed as mw-9t50azb: a regex with a comma cannot sit inside all(…).
