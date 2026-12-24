---
id: mw-cd1zfdy
title: Hold instruction counts in gate section 7 and judge wall-clock budgets by a reference — the director's ruling on the perf-under-load proposal
status: done
category: core/perf
verify: "all(contains tests/suite/perf.rs proc_pid_rusage, contains bench-baseline.json reference)"
docs:
  - docs/archive/PROPOSAL-perf-under-load.md#7-recommended
seq: 65
created: 2026-12-24T21:38Z
blocked-reason:
---

The director ruled on `docs/archive/PROPOSAL-perf-under-load.md` §8 on 2026-12-24, its four
decisions in order: *"yes, a, yes, sure."* The proposal's §7 is the design. What the four
answers rule in:

1. **Section 7 holds instruction counts.** Each run of a `perf::` test records its instruction
   count beside its wall-clock time. A test fails when the minimum of its seven counts is over
   1.5x its count in `bench-baseline.json`.
2. **A wall-clock budget on a loaded machine is not judged, and the gate says so.** Each test
   times a fixed reference between its runs. A wall-clock median over its budget fails when
   the reference reads within 1.1x of its baseline time. When the reference reads over that,
   the test passes and section 7's line says wall-clock was not judged, with the reference's
   number.
3. **`./verify_meshwork.sh --strict` and `scripts/preflight.sh` take "not judged" as a
   failure.**
4. **The reseed.** `bench-baseline.json` holds a count for each of the seven tests in place of
   its time, and the reference's time. A reseed keeps the lower of the reference's old time
   and its new one. `scripts/check-perf.sh` is the reseed and no wall of its own.

Where the count does not exist, which is any system but macOS, section 7 is what it is today.

Red first. The decision is a function of five numbers (the minimum count, the baseline count,
the wall-clock median, the budget, the reference's ratio) with four outcomes, and its tests
run in every build. The two tests the proposal names are then run by hand with
`scripts/perf-load/`: a `prime` that loads the store two more times fails on a quiet machine,
and unchanged code passes under load.

In the same commit: `CLAUDE.md` (the gates, override 3 on `check-perf.sh`) and DESIGN §14.
Session ritual 3's exception stays as the director wrote it: the gate can still fail on
unchanged code under a load the reference reads as quiet, and lifting it is his to say.

## log
- 2026-12-24T21:38Z created
- 2026-12-24T21:38Z open→blocked — a question for the director: Does gate section 7 hold instruction counts at 1.5x their baseline, and on a loaded machine is a wall-clock budget not judged (and said so) or failed as today? docs/pending/PROPOSAL-perf-under-load.md §8 has the four decisions, each with its numbers and what it leaves open.
- 2026-12-24T21:52Z blocked→open — director answered
- 2026-12-24T21:54Z handoff by claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
- 2026-12-24T22:00Z open→doing — claimed by claude (a2fc46f7-5410-43ba-b162-4fad57782e8e)
- 2026-12-24T22:18Z doing→done — verify exit 0 @ 65f5007+1

## comments
- 2026-12-24T21:52Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] director, asked "Does gate section 7 hold instruction counts at 1.5x their baseline, and on a loaded machine is a wall-clock budget not judged (and said so) or failed as today? docs/pending/PROPOSAL-perf-under-load.md §8 has the four decisions, each with its numbers and what it leaves open.": "yes, a, yes, sure."
- 2026-12-24T21:54Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] The director's reply, "yes, a, yes, sure.", answered the four decisions of `docs/archive/PROPOSAL-perf-under-load.md` §8 as they were put to him in session on 2026-12-24, in order. This session's reading of it, decision by decision: section 7 holds instruction counts at 1.5x their baseline (yes); on a loaded machine a wall-clock budget is not judged and the section's line says so with the reference's number (a); `--strict` and the pre-release pass take "not judged" as a failure (yes); the reseed, counts in place of the seven times and the reference's time beside them (sure). The body is rewritten to that. He was not asked about session ritual 3's exception, and it stays as he wrote it.
- 2026-12-24T22:18Z [claude (a2fc46f7-5410-43ba-b162-4fad57782e8e)] Built in 65f5007. `tests/suite/perf_wall.rs` is the decision and the reader of `bench-baseline.json`; `tests/suite/perf.rs` takes the numbers (`retired` is the `proc_pid_rusage` call, `reference_us` the reference, `Bench::run` and `Bench::hold` the loop every test shares); DESIGN §14b is the design as built.
  
  What the ruling left to the build, and how this session read it:
  - The strictness is the gate script's, not the tests': section 7 fails a `perf-not-judged` line under `--strict` or `PERF_STRICT=1`, and `scripts/preflight.sh` sets the second. `scripts/cut-release.sh` runs the gate with neither.
  - A reseed's "new" reference time is the lowest of the seven tests' medians in that run. Under `UPDATE_BASELINE=1` a test holds no count and its wall-clock budget is judged as ever.
  - With no `reference_us` row a median over its budget fails: nothing says the machine is loaded. A count the kernel reads as zero is no count.
  - `perf_wall::committed_baseline_has_a_row_for_every_perf_test` holds the file to the tests in every build, so a new `perf::` test is red in section 3 until it is seeded.
  
  What the runs showed that the proposal did not have:
  - Timed in-process, the reference's floor on this machine is 41.7 to 42.3 ms. The first seed, at load 9 to 12, took 45,991 us; a later reseed lowered it to 41,732.
  - At a load average near 10, with nothing over budget, the reference's median of seven read from 0.92x to 1.25x of its row across the runs. So the machine reads as loaded more often than its load average suggests. That only matters to a test already over its budget.
  - Under 128 burners the in-process reference read 2.14x to 5.42x, where the proposal's `spin` as a child read 2.22x to 2.62x.
  - Where the child's output goes does not move its time: a pipe, a file and /dev/null read within each other's noise for `ready`, `prime` and `stats` (21 rounds each).
  - A reseed taken with the load average in the 50s read every count within 0.3% of one taken at load 9.
  
  Not checked: `scripts/preflight.sh` was not run (it needs the network); the test binary was not compiled for any system but macOS, where `retired` is the stub that returns `None`.
  
  Session ritual 3's exception is as the director wrote it. What it still covers: a median over its budget while the reference reads within 1.1x.
