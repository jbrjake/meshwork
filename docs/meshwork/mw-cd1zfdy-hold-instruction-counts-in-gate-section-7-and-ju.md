---
id: mw-cd1zfdy
title: Hold instruction counts in gate section 7 and judge wall-clock budgets by a reference — as the director rules on the perf-under-load proposal
status: blocked
category: core/perf
verify: "all(contains tests/suite/perf.rs proc_pid_rusage, contains bench-baseline.json reference)"
docs:
  - docs/pending/PROPOSAL-perf-under-load.md#7-recommended
seq: 65
created: 2026-12-24T21:38Z
blocked-reason: a question for the director
director-question: "Does gate section 7 hold instruction counts at 1.5x their baseline, and on a loaded machine is a wall-clock budget not judged (and said so) or failed as today? docs/pending/PROPOSAL-perf-under-load.md §8 has the four decisions, each with its numbers and what it leaves open."
---

`docs/pending/PROPOSAL-perf-under-load.md` §7 is the design and §8 is what the director rules.
This task is the build of whatever he rules in, and it is rewritten to his words before any
code.

As proposed: each run of a `perf::` test records its instruction count beside its wall-clock
time, and each test times a fixed reference between its runs. Section 7 fails when the minimum
of seven counts is over 1.5x the test's count in `bench-baseline.json`. A wall-clock median
over its budget fails when the reference reads quiet, and is said and not judged when it reads
loaded. `bench-baseline.json` holds a count for each test and the reference's time, and
`scripts/check-perf.sh` is the reseed.

The two tests it has to pass, red first: a `prime` that loads the store two more times fails
on a quiet machine, and unchanged code passes under load. `scripts/perf-load/` has the slowed
`prime`, the corpora and the sampler that showed both on 2026-12-24.

If section 7 changes, `CLAUDE.md` (the gates, and session ritual 3's exception), DESIGN §14
and the baseline's perf paragraph change in the same commit.

## log
- 2026-12-24T21:38Z created
- 2026-12-24T21:38Z open→blocked — a question for the director: Does gate section 7 hold instruction counts at 1.5x their baseline, and on a loaded machine is a wall-clock budget not judged (and said so) or failed as today? docs/pending/PROPOSAL-perf-under-load.md §8 has the four decisions, each with its numbers and what it leaves open.
