---
id: mw-3hdpsc4
title: Propose a perf measurement the gate can hold while other work loads the machine — section 7 fails on unchanged code at load 50 and every close waits behind it
status: done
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
- 2026-12-24T20:11Z handoff by claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
- 2026-12-24T20:12Z handoff by claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
- 2026-12-24T21:04Z open→doing — claimed by claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
- 2026-12-24T21:38Z doing→done — verify exit 0 @ 94eed7b+9

## comments
- 2026-12-24T21:19Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] Measured on 2026-12-24 with `scripts/perf-load/measure.py` (new, uncommitted at the time of this note): the release binary of HEAD on the corpora `perf::` writes, 49 rounds a run, each run recording wall-clock, CPU time (user + sys), instructions retired and cycles. One run at the machine's own load of 48 to 56, one at 6 to 8.
  
  What the samples say about `prime`, quiet against loaded, as the number a gate would hold from seven samples:
  - wall median 46.8 ms quiet; 81 to 139 ms loaded.
  - wall minimum 42.0 quiet; 68 to 111 loaded. The first candidate fails the load falsifier, and in some windows fails the 100 ms budget too.
  - CPU median 42.5 quiet; 75 to 102 loaded. The second candidate fails it as well. This machine has 6 performance and 12 efficiency cores; under load the same work runs at about half the clock rate, so CPU time doubles while cycles rise about 1.2x.
  - instructions retired 501M or 633M quiet, 636M loaded. It has two states, and `/bin/cat` over the same 1,000 files shows the same two (200M and 335M): the kernel's cost of opening a file it no longer has cached, about 135K instructions a file. The user-space part is steady within 1%.
  
  A `prime` that loads the store three times reads 1,080M instructions quiet and at least 1,079M loaded, so a 1.5x wall on instructions sits between unchanged code at any load seen (1.27x at most) and that slowdown (2.16x). No other quantity measured leaves room for a wall.
  
  The first falsifier is false of section 7 as it stands: that slowed `prime` has a wall median of 76 ms on the quieter machine, under the 100 ms budget. Only `scripts/check-perf.sh`'s 1.5x wall would catch it, and the gate does not run that script.
  
  The reference workload (30M xorshift steps) ran 1.85x slower loaded while the verbs ran 2.3x to 3.6x slower, so it can say the machine is loaded and cannot scale a budget.
- 2026-12-24T21:38Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] Written: `docs/pending/PROPOSAL-perf-under-load.md`, its line in `docs/pending/README.md`, and `scripts/perf-load/` (the sampler, the report, the corpus writer, the reference workload, and the six runs' samples as `samples-2026-12-24.csv`). Every table of the proposal from §3 on prints from that file.
  
  What it found, beyond the earlier note on this task:
  - Six runs: quiet (load 6 to 8), the director's sessions at 19 to 26 and at 48 to 56, and 64, 96 and 128 `yes` burners (load up to 182). Burners are a different load: 64 of them moved `prime`'s wall-clock median to 51 to 58 ms where his sessions at 48 to 56 moved it to 81 to 139.
  - Against a 1.5x wall drawn from the quiet run, only instructions retired pass unchanged `prime` in every run and fail the slowed one. Wall-clock minimum and CPU minimum fail the slowed one and fail unchanged code under load. The table is the proposal's §5.
  - The count's noise only adds, so the number to hold is the minimum of seven, against a baseline that is a minimum of seven.
  - A 1.5x wall on time fails unchanged code even behind the reference: at 64 burners the reference read 1.06x at most while `q` and `stats` ran at 2.0x to 2.5x. So the proposal's baseline file holds counts and one time, the reference's.
  - At 96 burners `stats` went over its budget (1,109 ms) with the reference at 1.19x to 1.44x, so the reference's line between quiet and loaded has to sit near 1.1x. It is a number picked from six runs, and the proposal says so.
  
  Not measured: his sessions at load 59 to 137, `start`, and anything on Linux.
  
  The gate on this tree, run once at load 3 to 15: all sections pass, exit 0. Section 7 read portfolio_20_repos 32, portfolio_strand_20_repos 31, prime_1k 43, q_pulse_1k_cold 193, ready_1k_cold 29, start_1k 25, stats_1k_cold 209.
  
  The proposal's §8 is four decisions for the director. Nothing is built, no budget moved and no row was reseeded.
