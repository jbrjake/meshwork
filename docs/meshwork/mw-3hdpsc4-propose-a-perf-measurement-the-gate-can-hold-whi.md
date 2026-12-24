---
id: mw-3hdpsc4
title: Propose a perf measurement the gate can hold while other work loads the machine — section 7 fails on unchanged code at load 50 and every close waits behind it
status: open
category: core/perf
verify: exists docs/pending/PROPOSAL-perf-under-load.md
docs:
  - tests/suite/perf.rs
seq: 65
created: 2026-12-24T16:47Z
---

The gate's perf section (§7) times wall-clock medians against fixed budgets, and the machine
it runs on is shared with the director's other sessions. When their load is sustained, §7
fails on code that has not slowed, a different set of medians each run, and every close
waits behind it.

The record:
- 2026-11-18, load 32: every median about doubled at once.
- 2026-12-02, load 24: medians 3 to 6 times baseline; five fixes queued in `doing`.
- 2026-12-23, load 40 to 67: four whole gates failed on §7 alone; a loop that probed the
  15-second section and gated when it passed took 15 failed probes, about 28 minutes.
- 2026-12-24, load 59 to 137: three gates failed on §7 (prime_1k 110, 199, 144 ms against
  100). `prime` with no registry on this store: median 159 ms at HEAD and 146 ms at the
  installed v0.6.0, minimum 83.5 and 82.6 ms, 21 alternating runs. The release binary
  misses the budget on the loaded machine too.

The director, 2026-12-24: *"dude i have other stuff working on this box and you can't hold
everything up waiting for it to be free"*.

The baseline's rule stands: never lower a threshold to pass a gate; fix the code or the
measurement. This task is the measurement. Write the proposal to `docs/pending/`, with
numbers, for his ruling. What to weigh, each against two falsifiers (it still fails a
deliberate 2x slowdown of `prime` on a quiet machine, and it passes unchanged code at load
50 and up):
- the minimum of N runs in place of the median: the sample the other load touched least;
- the child's CPU time (user + sys) in place of wall-clock, with what that hides (a verb
  that waits on I/O or spawns);
- a fixed reference workload timed in the same run, to tell "the machine is slow" from
  "the code is slow", reported and not used to scale a budget.

`scripts/check-perf.sh` and `bench-baseline.json` are the 1.5x drift wall under the same
budgets and take the same answer.

## log
- 2026-12-24T16:47Z created
