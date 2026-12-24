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
handoff: | # 2026-12-24T20:12Z claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
  Nothing is written for this task yet: no proposal, no measuring script.
  The body has the record and the three candidates to weigh, each against
  its two falsifiers. This brief is what the session of 2026-12-24 adds.
  
  Where the numbers come from:
  - `tests/suite/perf.rs`: seven tests. Each takes `REPS` (7) wall-clock
  samples of a spawned release binary, `median_ms` of them, a fixed budget
  in an `assert!`, and prints `perf-median <name> <ms>`. `synth_portfolio`
  writes the 20-repo corpus two of them time.
  - The gate's section 7 (`verify_meshwork.sh`) runs them serially on a
  release build and fails on any assert. `scripts/check-perf.sh` reads the
  same lines against `bench-baseline.json` at 1.5x. Nothing runs that
  script but a person.
  
  Two more data points, both 2026-12-24 on the code of commit 8567e57:
  - Load 51 to 65, the two portfolio tests alone: `portfolio_20_repos` 68
  ms, `portfolio_strand_20_repos` 72 ms.
  - Load 50 rising to 74, the whole section: `portfolio_20_repos` 97,
  `portfolio_strand_20_repos` 95, `prime_1k` 102 (the one failure, budget
  100), `q_pulse_1k_cold` 546, `ready_1k_cold` 58, `start_1k` 50,
  `stats_1k_cold` 566. Their baselines: 27, none, 35, 167, 25, 24, 190.
  The factor over baseline ran from 2.1 to 3.6 inside one run, so no one
  scale turns a loaded median into a quiet one. That bears on the third
  candidate, the reference workload.
  
  One thing the proposal has to settle that the body does not name:
  `bench-baseline.json`'s `portfolio_strand_20_repos` row is 72, observed
  at load 51 to 65. Every other row was taken on a quiet machine. On one,
  this row is high by about 2.5x and its wall is loose. The proposed
  measurement has to say how a row added under load gets a true number.
  
  What remains is all of it. The deliverable is
  `docs/pending/PROPOSAL-perf-under-load.md`, with numbers, and its line
  in `docs/pending/README.md` naming the decision it waits on. No budget
  moves and no row is reseeded before the director rules.
  
  Two things to carry in:
  - The gate is run once. On a failure of section 7 alone, with the
  medians up together and `uptime` showing the load, the item closes on
  the other sections and the commit carries the medians and the load
  (CLAUDE.md, session ritual 3).
  - The body's first falsifier names a quiet machine, and the director's
  ruling is that work does not wait for one. Measure at the load there is
  and say what load it was. If a falsifier cannot be run without a quiet
  machine, that is a question for him, not a loop.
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
- 2026-12-24T20:11Z handoff by claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
- 2026-12-24T20:12Z handoff by claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
