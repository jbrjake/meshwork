# scripts/perf-load — the measurements behind the perf-under-load proposal

`docs/archive/PROPOSAL-perf-under-load.md` asks what number gate section 7 can hold while other
work loads the machine. These scripts produce its numbers: the verbs section 7 times, run on
the corpora it writes, with four quantities recorded for every run.

**macOS only.** Instructions retired and cycles come from `proc_pid_rusage`, which answers for
a process's own child without privileges. `/usr/bin/time -l` prints the same two counts.

**They load the machine when told to.** `--burners K` starts K `yes` processes for the length
of a run and stops them when it ends. Without the flag a run adds nothing but the verbs.

## Build

Two release binaries, the corpora and the reference workload, in a directory outside the tree:

    W=<a scratch directory>; mkdir -p $W/bin
    cargo build --release && cp target/release/meshwork $W/bin/meshwork-head
    # apply the slowdown below to src/cli/prime.rs, then:
    cargo build --release && cp target/release/meshwork $W/bin/meshwork-slow
    git checkout src/cli/prime.rs && cargo build --release
    rustc -O scripts/perf-load/corpus.rs -o $W/bin/corpus && $W/bin/corpus $W/corpus
    rustc -O scripts/perf-load/spin.rs -o $W/bin/spin
    git -C $W/corpus/commented/synth1k init -q && git -C $W/corpus/plain/synth1k init -q

The slowdown is a deliberate one, never committed: `prime` loads the store `PERF_SLOW` more
times before the load it uses. In `run`, ahead of `let store = load_repo(&root)…`:

    let extra: usize = std::env::var("PERF_SLOW").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for _ in 0..extra {
        let _ = load_repo(&root).map_err(|e| e.to_string())?;
    }

## Run

    python3 -I scripts/perf-load/measure.py $W <label>                                  # the load there is
    python3 -I scripts/perf-load/measure.py $W <label> --burners 64 --until-load 50     # a load it makes
    python3 -I scripts/perf-load/report.py $W/samples.csv --quiet <label>               # the tables

`samples-2026-12-24.csv` is the six runs the proposal reports, and its tables print from it:

    python3 -I scripts/perf-load/report.py scripts/perf-load/samples-2026-12-24.csv --quiet quiet

Its runs: `quiet`, the machine at load 6 to 8; `sessions-mid` and `sessions-high`, the director's
other sessions at load 19 to 26 and 48 to 56; `burn-64`, `burn-96` and `burn-128`, that many
burners. The first two runs taken carry no `sys_ms`.

## What each one does

- `corpus.rs`: writes the stores `perf::` writes, from the same generator and seeds, to a
  directory that outlives the run: 1,000 tasks, 1,000 tasks with three comments each, and the
  20 registered repos of 50 tasks, once plain and once with the strand's root.
- `spin.rs`: the reference workload, a fixed count of xorshift steps on one thread.
- `measure.py`: rounds of every case in turn, so all cases see the same load. The cases are the
  reference; `prime` on HEAD; `prime` on the slowed binary at 0, 1 and 2 extra loads; `ready`;
  `portfolio ready`; `portfolio strand`; `q` over `pulse`; `stats`; and `/bin/cat` over the
  1,000 task files, which is what the kernel alone charges to open and read them. `start` is
  not sampled: it writes, so every run would need a fresh task. `q` and `stats` run every
  second round. A row is a run: wall-clock milliseconds, CPU milliseconds (user + sys, with
  reaped children), the sys part, instructions retired, cycles, and the 1-minute load average
  when its round began.
- `report.py`: the proposal's tables. A gate holds one number from seven samples, so each
  statistic is taken over every window of seven consecutive samples of a case, and a table
  shows the lowest and the highest window. The falsifier table draws a 1.5x wall from the
  quiet run and asks whether unchanged `prime` stays under it in every run and the slowed
  `prime` goes over it.

## What the numbers are not

- A round spreads a case's seven samples over seven rounds, several seconds under load. The
  gate takes its seven back to back, so its samples are closer in time than a window's.
- `yes` loads the processors and nothing else. The director's sessions also churn files and
  memory, and the run at the machine's own load is the one that shows that.
- Wall-clock here includes Python's `fork`, so it reads a few milliseconds over the gate's own
  medians for the same verb.
