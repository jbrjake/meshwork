# PROPOSAL — a perf number the gate can hold on a loaded machine

**Status: ruled in on 2026-12-24.** The director, to §8's four decisions in order: *"yes, a,
yes, sure."* Section 7 holds instruction counts at 1.5x their baseline. On a loaded machine a
wall-clock budget is not judged, and the section's line says so. `--strict` and the
pre-release pass take "not judged" as a failure. `bench-baseline.json` is reseeded as counts,
with the reference's time. The build is a task in the store, and DESIGN §14 takes the design
in the build's commit.

Gate section 7 times seven verbs, takes the median of seven wall-clock runs of each, and fails
when a median is over a fixed budget. The machine it runs on also runs the director's other
sessions. Under their load section 7 fails on code that has not slowed: on 2026-11-18 at load
32, on 2026-12-02 at load 24, four whole gates on 2026-12-23 at load 40 to 67, three on
2026-12-24 at load 59 to 137. The director, 2026-12-24: *"dude i have other stuff working on
this box and you can't hold everything up waiting for it to be free"*. The baseline's rule
stands: never lower a threshold to pass a gate; fix the code or the measurement. This is the
measurement.

A measurement that answers has to pass two tests. It still fails a deliberate 2x slowdown of
`prime` on a quiet machine. It passes unchanged code at load 50 and up.

Measured 2026-12-24 on the release build of commit `94eed7b`, on the machine the gate runs
on: 6 performance cores and 12 efficiency cores. Every number but §1's medians is in
`scripts/perf-load/samples-2026-12-24.csv` and every table from §3 on prints from it; the
README there is the method.

```
python3 -I scripts/perf-load/report.py scripts/perf-load/samples-2026-12-24.csv --quiet quiet
```

## 0. The answer in six lines

1. **None of the three candidates passes both tests.** At the director's load of 48 to 56,
   unchanged `prime` read 68 to 111 ms as the minimum of seven wall-clock runs and 75 to 102 ms
   as the median of seven CPU times. Quiet, they read 42 to 47 and 39 to 48 (§3).
2. **CPU time moves because the clock does.** The same instructions in the same cycles took
   1.7x the CPU time under his load: the work ran at 2.5 GHz where it runs at 4.3 quiet (§3).
3. **Section 7 fails the first test today.** A `prime` slowed to 1.8x reads 76 ms quiet, under
   its 100 ms budget. A slowdown has to reach 2.5x to 36x before any budget fails (§1).
4. **A fourth number passes both: instructions retired.** Every sample of unchanged `prime`
   read 510M to 641M, at loads from 6 to 182. The slowed `prime` never read under 1,071M (§4,
   §5).
5. **The reference workload says the machine is loaded and nothing more.** It ran 1.5x to 2.0x
   slow under his load while the verbs ran 1.6x to 4.2x slow, so it cannot scale a budget (§6).
6. **Recommended:** section 7 holds instruction counts at 1.5x their baseline at any load, and
   holds the wall-clock budgets when the reference says the machine can deliver them (§7).

## 1. What section 7 holds today

| Test | Budget ms | Baseline row ms | Median ms, 2026-12-24 at load 6 to 12 | Slowdown that fails the budget |
|---|---|---|---|---|
| `prime_1k` | 100 | 35 | 40 | 2.5x |
| `ready_1k_cold` | 100 | 25 | 29 | 3.4x |
| `start_1k` | 100 | 24 | 25 | 4.0x |
| `q_pulse_1k_cold` | 1,000 | 167 | 207 | 4.8x |
| `stats_1k_cold` | 1,000 | 190 | 225 | 4.4x |
| `portfolio_20_repos` | 1,000 | 27 | 32 | 31x |
| `portfolio_strand_20_repos` | 1,000 | 72 | 28 | 36x |

The medians are the tests' own `perf-median` lines, from one run of section 7's command. The
budgets are the requirement, and they are loose. The tighter wall is
`scripts/check-perf.sh`: 1.5x a row of `bench-baseline.json`. The gate does not run it, and
under load it would fail more often than the budgets do.

The strand row is 72 because it was seeded at load 51 to 65. Its number is 28.

## 2. The runs

Six runs, each a number of rounds, each round one run of every verb in turn. `start` is not
among them: it writes.

| Run | What loaded the machine | 1-minute load | Rounds |
|---|---|---|---|
| quiet | nothing of note | 6 to 8 | 49 |
| sessions-mid | the director's other sessions | 19 to 26 | 49 |
| sessions-high | the director's other sessions | 48 to 56 | 49 |
| burn-64 | 64 `yes` processes | 51 to 89 | 28 |
| burn-96 | 96 `yes` processes | 66 to 107 | 21 |
| burn-128 | 128 `yes` processes | 102 to 182 | 21 |

The two kinds of load are not alike. Sixty-four burners at load 51 to 89 moved `prime`'s
wall-clock median to 51 to 58 ms; his sessions at load 48 to 56 moved it to 81 to 139. The
load average counts processes that want a processor, and says nothing of what they do to the
clock, the files or the memory. His sessions are the load that fails the gate, so
`sessions-high` is the run the second test means.

A slowed `prime` stands in for the 2x slowdown: the same commit with a `prime` that loads the
store two more times. Quiet, it takes 1.8x the wall-clock of the same binary with no extra
load, 1.9x the CPU time and 2.16x the instructions. A second one, with one extra load, takes
1.44x the wall-clock and 1.58x the instructions.

## 3. The three candidates

A gate holds one number from seven samples. Each cell is the lowest and the highest that number
came out, over every seven consecutive samples of unchanged `prime` in a run. Times are ms,
counts are millions.

| Held number | quiet | sessions-mid | sessions-high | burn-64 | burn-96 | burn-128 |
|---|---|---|---|---|---|---|
| wall median (today's) | 44 to 52 | 61 to 108 | 81 to 139 | 51 to 58 | 70 to 78 | 126 to 169 |
| wall minimum | 42 to 47 | 51 to 97 | 68 to 111 | 48 to 54 | 54 to 65 | 107 to 147 |
| CPU median | 39 to 48 | 56 to 87 | 75 to 102 | 45 to 49 | 41 to 47 | 52 to 57 |
| CPU minimum | 38 to 43 | 46 to 85 | 63 to 94 | 42 to 45 | 39 to 43 | 46 to 49 |
| cycles median | 140 to 173 | 151 to 177 | 170 to 216 | 158 to 177 | 145 to 170 | 173 to 190 |
| instructions median | 513 to 635 | 515 to 634 | 635 to 638 | 512 to 514 | 513 to 515 | 521 to 634 |
| instructions minimum | 511 to 633 | 512 to 633 | 511 to 636 | 510 to 512 | 511 to 512 | 510 to 515 |

**The minimum of seven wall-clock runs** is lower than the median and moves with it. Under his
load no sample of the seven is untouched: the least-touched one took 1.5x to 2.4x its quiet
time.

**The child's CPU time** holds against burners, which only make a process wait, and fails
against his sessions. The reference workload shows why. It ran 151.7M instructions in 188.9M
cycles quiet and 152.8M in 189.8M under his load: the same work. Its CPU time went from 44.3 ms
to 75.2. Cycles a second fell from 4.3 GHz to 2.5: under load the work runs on the efficiency
cores or at a lower clock rate, and a millisecond of CPU time buys less.

**The reference workload** is §6.

The other verbs under his load at 48 to 56, each number as a multiple of the verb's quiet
median:

| Verb | wall median | wall minimum | CPU median | cycles median |
|---|---|---|---|---|
| `prime` | 1.74 to 2.97 | 1.45 to 2.36 | 1.75 to 2.40 | 1.09 to 1.39 |
| `ready` | 1.63 to 2.56 | 1.45 to 2.33 | 1.63 to 2.38 | 1.11 to 1.28 |
| `portfolio ready` | 1.64 to 2.60 | 1.49 to 2.26 | 1.63 to 2.39 | 1.13 to 1.33 |
| `portfolio strand` | 1.64 to 2.62 | 1.49 to 2.33 | 1.67 to 2.48 | 1.17 to 1.41 |
| `q` over `pulse` | 2.22 to 3.80 | 1.72 to 3.26 | 2.06 to 2.42 | 1.25 to 1.41 |
| `stats` | 2.11 to 4.15 | 1.72 to 3.77 | 2.06 to 2.37 | 1.27 to 1.38 |

## 4. Instructions retired

macOS counts the instructions a process retires and answers for a process's own child with no
privilege (`proc_pid_rusage`; `/usr/bin/time -l` prints the same count). The count is what the
code did, whatever clock it ran on.

Every sample of every run, 111 to 217 a verb, in millions:

| Verb | Lowest | Highest | Highest over lowest |
|---|---|---|---|
| the reference | 151 | 158 | 1.04 |
| `prime` | 510 | 641 | 1.26 |
| `ready` | 422 | 568 | 1.34 |
| `portfolio ready` | 456 | 597 | 1.31 |
| `portfolio strand` | 438 | 576 | 1.32 |
| `q` over `pulse` | 3,163 | 3,323 | 1.05 |
| `stats` | 3,585 | 3,753 | 1.05 |
| `/bin/cat` over the 1,000 task files | 200 | 339 | 1.70 |

The count has two states, not a spread. `prime` reads about 514M or about 635M, and 4 of its
217 samples fall between. `cat` over the same files reads about 209M or about 337M, so the
difference is not meshwork's: it is what the kernel charges to open 1,000 files it no longer
holds ready, 120,000 to 130,000 instructions a file. Which state a run lands in does not
follow the load: most of `prime`'s samples were in the higher state in the quiet run and under
his sessions at 48 to 56, and in the lower under 64 and 96 burners. The higher state is at
most 1.34x the lower, on `ready`, and the code's own share is steady: the reference, which
opens no file, moved 4% across every run.

What the count hides is waiting. A sleep, a lock held elsewhere, a slow disk and a child
process add wall-clock time and no instructions: a child's count is its own, and `prime` runs
`git`. So the count replaces no wall-clock budget. It is the drift wall that wall-clock cannot
be under load.

Where the count does not exist, section 7 is what it is today. Linux has a counter of its own
(`perf_event_open`); whether a box meshwork is built on grants it was not checked.

## 5. The two tests

The wall is the baseline rule's 1.5x. A baseline is whatever a quiet gate could have recorded,
so the wall is drawn twice: from the lowest quiet window, which unchanged code under any load
must stay under, and from the highest, which the slowed `prime` must go over while quiet.

| Held number | Unchanged, quiet | Unchanged, highest of any run | Passes unchanged under load | Slowed 1.8x, quiet lowest | Fails it |
|---|---|---|---|---|---|
| wall median | 43.5 to 52.3 | 168.7 | no | 72.8 | no |
| wall minimum | 42.0 to 46.8 | 147.4 | no | 72.0 | yes |
| CPU median | 38.7 to 47.9 | 102.0 | no | 68.9 | no |
| CPU minimum | 37.6 to 42.7 | 94.0 | no | 68.1 | yes |
| cycles median | 140.4 to 172.8 | 215.8 | no | 269.8 | yes |
| instructions median | 512.7 to 635.1 | 637.6 | yes | 1,077.1 | yes |
| instructions minimum | 510.6 to 632.7 | 635.7 | yes | 1,076.0 | yes |

Instructions pass both. No time-based number passes unchanged code under load, and cycles miss
by a little (215.8 against a wall of 210.6). Against the fixed 100 ms budget in place of a
1.5x wall, no time-based number fails the slowed `prime`, which reads 68 to 85 ms across its
quiet windows, and only the CPU minimum keeps unchanged `prime` under it in every run (94 ms
at its highest).

The smaller slowdown, 1.44x in wall-clock, read 787M at its lowest. That is over a wall drawn
from the lower state (766M) and under one drawn from the higher (949M). So a baseline count
is the minimum of its seven samples, and the gate holds the minimum of its own seven: the
count's noise only adds, and the minimum is the lower state whenever one sample lands in it.

## 6. What the reference can say

The reference is 30 million xorshift steps on one thread, 45 ms quiet. Its wall-clock median
of seven, as a multiple of quiet, beside the highest wall-clock median each verb reached in
the run. A star is over the budget.

| Run | Reference | `prime` (100) | `ready` (100) | `portfolio ready` (1,000) | `portfolio strand` (1,000) | `q` over `pulse` (1,000) | `stats` (1,000) |
|---|---|---|---|---|---|---|---|
| quiet | 0.99 to 1.04 | 52 | 37 | 39 | 37 | 207 | 248 |
| burn-64 | 1.02 to 1.06 | 58 | 41 | 46 | 43 | 411 | 548 |
| burn-96 | 1.19 to 1.44 | 78 | 39 | 46 | 38 | 956 | 1,109* |
| sessions-mid | 1.33 to 1.88 | 108* | 71 | 75 | 74 | 495 | 562 |
| sessions-high | 1.51 to 2.03 | 139* | 88 | 94 | 88 | 731 | 926 |
| burn-128 | 2.22 to 2.62 | 169* | 93 | 117 | 115 | 1,420* | 1,457* |

It cannot scale a budget. In one run the reference slowed 1.5x to 2.0x while the verbs slowed
1.6x to 4.2x, and against burners `stats` slowed 5x while the reference slowed 1.2x to 1.4x:
`stats` spreads over threads and the reference is one.

It can say the machine is loaded. In every run where a budget failed on unchanged code the
reference read at least 1.19x, and in the two runs where none failed it read at most 1.06x.

## 7. Recommended

Section 7 keeps its seven tests and their seven runs. Each run records its wall-clock time and
its instruction count, and each test times the reference between its runs. Then:

| Instructions, minimum of seven | Wall-clock median | Reference | Section 7 |
|---|---|---|---|
| over 1.5x the baseline count | any | any | fails: the code does more work |
| within | within budget | any | passes |
| within | over budget | over 1.1x its baseline | passes, and its line says so: wall-clock not judged, machine 1.9x slow |
| within | over budget | within | fails: the code waits |

- `bench-baseline.json` holds an instruction count for each test in place of its time, and one
  time, the reference's. No test keeps a time row: at 64 burners the reference read quiet
  (1.06x at most) while `q` and `stats` ran at 2.0x to 2.5x, so a 1.5x wall on time fails
  unchanged code even behind the reference. The budgets are the walls on time.
- The 1.5x wall moves from `scripts/check-perf.sh` into the tests, where the gate runs it. The
  script stays as the reseed.
- A row added under load gets a true number because the row is a count: the minimum of seven,
  which no load here moved past the two file states. The reference's time is the one number
  that needs a quiet machine, and it is a floor the machine cannot beat, so a reseed keeps the
  lower of the old time and the new. A time seeded under load is too high until a quieter
  reseed lowers it, and while it is too high it reads a loaded machine as quiet: budgets fail
  that should not have been judged, and none pass that should have failed.
- The third row is the judgment session ritual 3 has a session make by hand from `uptime`. The
  gate would make it with a number, and the ritual's exception would have nothing left to do.
- The build is about 150 lines in `tests/suite/perf.rs`: one `unsafe` call to
  `proc_pid_rusage` (`libc` is a dependency already), the reference loop, the table above. It
  adds about 0.3 s a test.

What this leaves open:

1. **The third row passes a change that only waits, while the machine is loaded.** A new
   sleep, a lock or thirty runs of `git` add no instructions to the parent. The change fails
   at the first gate on a quiet machine, not before.
2. **The reference is one thread and 1.1x is a number picked from six runs.** It sits between
   1.06x, the most a run with no failed budget read, and 1.19x, the least a run with one did.
   A load under which `stats` fails its budget while the reference reads under 1.1x would fail
   the gate on unchanged code. None of the six runs is one.
3. **A count seeded when all seven samples met the higher state is up to 1.34x high**, and
   that test's wall is that much looser until the next reseed.
4. **macOS only.** On any other system section 7 is today's.
5. **A new toolchain, dependency or macOS moves the counts**, as a new machine moves the
   times. The rows are reseeded and the diff reviewed, as now.

## 8. What the director decides

1. **Whether section 7 holds instruction counts at 1.5x their baseline.** Recommended: yes. It
   is the one number measured that fails a 2x slowdown and passes unchanged code under load,
   and today nothing in the gate fails a 2x slowdown at all.
2. **What a wall-clock budget does on a loaded machine.**
   (a) Not judged, and the section's line says so with the reference's number. Recommended.
   Its cost is hole 1.
   (b) It fails as today, and a session closes by hand under ritual 3, now with the counts as
   its evidence that the code did not slow. No hole, and every loaded close stays a judgment.
3. **Whether `--strict` and the pre-release pass take "not judged" as a failure.**
   Recommended: yes. A release is his call and rare, and it is where hole 1 closes for certain.
4. **The reseed.** The seven times in `bench-baseline.json` become seven counts and the
   reference's time joins them. The strand row's 72 goes with the rest.

## 9. What was not measured

- His sessions at load 59 to 137, the record's worst. The highest of his loads here is 48 to
  56. Burners reached 182 and the counts stayed in their two states.
- `start`, and every verb on Linux.
- What moves a store's files between the two states. `cat` shows the cost is the kernel's and
  the samples bound it; nothing here says when it is paid.
- A probe outside the samples file read 838M and 810M for `prime` on the first run after a
  pause, once each: 1.6x the lower state. A minimum of seven ignores a high sample.
