---
id: mw-cd1zfdy
title: Hold instruction counts in gate section 7 and judge wall-clock budgets by a reference — the director's ruling on the perf-under-load proposal
status: open
category: core/perf
verify: "all(contains tests/suite/perf.rs proc_pid_rusage, contains bench-baseline.json reference)"
docs:
  - docs/archive/PROPOSAL-perf-under-load.md#7-recommended
seq: 65
created: 2026-12-24T21:38Z
blocked-reason:
handoff: | # 2026-12-24T21:54Z claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
  Nothing is built. The director's ruling is recorded on this task and its
  body is rewritten to it. `docs/archive/PROPOSAL-perf-under-load.md` §7
  is the design, and `scripts/perf-load/` holds the measurements and the
  tools that took them.
  
  Where the code goes:
  - `tests/suite/perf.rs`, 323 lines: seven tests, each a loop of `REPS`
  (7) runs through `assert_cmd`, timed with `Instant` and held by an
  `assert!` on `median_ms`. `assert_cmd` owns its child, so a sampler
  that reads the count spawns with `std::process::Command` and waits by
  hand: `waitid(P_PID, pid, …, WEXITED | WNOWAIT)`, then
  `proc_pid_rusage(pid, RUSAGE_INFO_V4, …)` on the zombie, then the
  reap.
  `scripts/perf-load/measure.py` does exactly that through ctypes, and its
  counts matched `/usr/bin/time -l`.
  - `libc` is a dependency already and exports `proc_pid_rusage`,
  `rusage_info_v4` (with `ri_instructions`) and `RUSAGE_INFO_V4` for
  Apple targets. `unsafe_op_in_unsafe_fn` is denied in `Cargo.toml`.
  - The reference is 30M xorshift steps, 45 ms quiet on this machine
  (`scripts/perf-load/spin.rs`). Timed in-process it needs
  `std::hint::black_box`, or the loop folds away.
  - `bench-baseline.json`; `scripts/check-perf.sh`, which today walls at
  1.5x in Python and reseeds with `UPDATE_BASELINE=1`;
  `verify_meshwork.sh` section 7, whose pass line is where "not judged"
  is said and where `STRICT` turns it into a failure;
  `scripts/preflight.sh`.
  - The suite's files are held to 500 lines, so the sampler and the
  decision may want a module of their own beside `perf.rs`.
  
  What the samples prove (`scripts/perf-load/samples-2026-12-24.csv`):
  - Unchanged `prime` read 510M to 641M in every run, at loads from 6 to
  182, and the `prime` slowed to 1.8x never read under 1,071M.
  - A count has two states, up to 1.34x apart on `ready`: the kernel's
  cost of opening files it no longer holds ready. The noise only adds,
  so both the seed and the gate take the minimum of seven.
  - The reference read at most 1.06x in the runs where no budget failed
  and at least 1.19x in the runs where one did. 1.1x sits between.
  
  What remains is all of it. The slowed `prime` is a patch the README in
  `scripts/perf-load/` prints, never committed: a release build with it,
  copied out, and `git checkout` of the file after.
  
  Two questions stay held and prime leads with them. The director said of
  both on 2026-12-24, in session: "i'm not answering right now ... leave
  them." Each task carries that as a comment.
  
  The gate ran once on 2026-12-24 at load 3 to 15 and every section
  passed. Nothing is uncommitted and nothing is pushed.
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

## comments
- 2026-12-24T21:52Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] director, asked "Does gate section 7 hold instruction counts at 1.5x their baseline, and on a loaded machine is a wall-clock budget not judged (and said so) or failed as today? docs/pending/PROPOSAL-perf-under-load.md §8 has the four decisions, each with its numbers and what it leaves open.": "yes, a, yes, sure."
- 2026-12-24T21:54Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] The director's reply, "yes, a, yes, sure.", answered the four decisions of `docs/archive/PROPOSAL-perf-under-load.md` §8 as they were put to him in session on 2026-12-24, in order. This session's reading of it, decision by decision: section 7 holds instruction counts at 1.5x their baseline (yes); on a loaded machine a wall-clock budget is not judged and the section's line says so with the reference's number (a); `--strict` and the pre-release pass take "not judged" as a failure (yes); the reseed, counts in place of the seven times and the reference's time beside them (sure). The body is rewritten to that. He was not asked about session ritual 3's exception, and it stays as he wrote it.
