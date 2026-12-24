---
id: mw-zg0qdxb
title: Pass over a runner that is down for the next that satisfies the run
status: done
category: core/verify
discovered-from: mw-9t3t1d0
verify: run cargo test e2e::runner_passes_over
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
seq: 20
created: 2026-12-24T00:34Z
---

The director, 2026-12-23, in session, on being told that only the first runner that fits is
tried and that a close fails when it is down: "fix the first box listed thing rather than have the
docs reflect a bug. it should try all that work if needed until it finds one that's up."

This reverses one line of mw-9t3t1d0's shape ("When the chosen runner fails, the verify fails and
no other runner is tried") and the clause of MW-E7 written from it.

**What.** A `run` is offered to every runner that satisfies it, in the file's order with the
machine last, until one is up. The verify fails for want of a runner only when none that satisfies
is up, and the refusal names each one tried and why.

**Read into his words, and to say so in the docs:**

- Up means the runner answered `describe`. A command that cannot be spawned, a `describe` that
  exits non-zero and one that passes its clock are down, and the next runner is tried.
- Once a `run` has started on a runner, its verdict is final. A failing test, a timeout or a
  dropped connection there is never retried elsewhere: a test that fails on one box and passes on
  the next is not a pass.
- A runner that answers with a description the clone's file does not record is up and
  misdescribed. That stays a refusal, by the ruling of 2026-12-23 on mw-9t3t1d0 ("i am good with 1
  and 2"): passing it over would leave a wrong record unseen.
- The machine is a runner like the others. A `run` with no `on=` therefore ends on the machine
  when every box is down. A `run` that must never build on the laptop says `on=`.
- `MESHWORK_RUNNER=<name>` still narrows the choice to one runner; when that one is down the
  verify fails.
- Each runner passed over is said on stderr as it happens, and a runner found down is not asked
  again by a later `run` of the same verify.

REQUIREMENTS MW-E7, DESIGN §12b Runners, TRACE, the skill's `references/runners.md` and the tests
that held the old line change in the same commit.

## log
- 2026-12-24T00:34Z created
- 2026-12-24T00:34Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-24T00:48Z doing→done — verify exit 0 @ 1c8b02c+2

## comments
- 2026-12-24T00:48Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] Closed on a green gate at 1c8b02c. Played by hand with two stub boxes: with the first down the close passed on the second and said "note: sierra is down (…) — passed over for a runner that is up"; with both down a run that asks for Linux failed, naming each. Three deliberate breaks were each caught by a test: a failed run retried elsewhere, a wrong record routed around, and a box found down asked a second time. Not played against a real box: november was not brought up for this.
