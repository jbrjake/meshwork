#!/usr/bin/env python3
"""Sample the verbs gate section 7 times, four quantities a run.

    python3 -I scripts/perf-load/measure.py <work> <label> [--rounds N]
        [--burners K] [--until-load L]

<work> holds `bin/meshwork-head`, `bin/meshwork-slow`, `bin/spin` and
`corpus/` (the README builds them). `meshwork-slow` is HEAD with a
`prime` that loads the store `PERF_SLOW` more times. Every round runs
each case once, in turn, so all of them see the same load. A run records wall-clock time,
the child's CPU time (user + sys, with the children it reaped),
instructions retired and cycles; the last two come from
`proc_pid_rusage`, which macOS answers for a process's own child.

`--burners K` starts K `yes` processes first and stops them at the end.
`--until-load L` then waits for the 1-minute load average to reach L.
Rows are appended to `<work>/samples.csv`.
"""
import argparse
import csv
import ctypes
import glob
import os
import subprocess
import sys
import time

LIBC = ctypes.CDLL(None, use_errno=True)
P_PID, WEXITED, WNOWAIT = 1, 0x4, 0x20
RUSAGE_INFO_V4 = 4
INSTRUCTIONS, CYCLES = 29, 30  # indexes into rusage_info_v4's u64 fields
FIELDS = [
    "label", "burners", "round", "load", "case",
    "wall_ms", "cpu_ms", "sys_ms", "instr", "cycles",
]


class RusageInfoV4(ctypes.Structure):
    _fields_ = [("uuid", ctypes.c_uint8 * 16), ("u64", ctypes.c_uint64 * 35)]


def sample(argv, cwd, env):
    """One run, as the fields of a row."""
    start = time.perf_counter_ns()
    child = subprocess.Popen(
        argv, cwd=cwd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    )
    info = ctypes.create_string_buffer(128)
    while LIBC.waitid(P_PID, child.pid, info, WEXITED | WNOWAIT) != 0:
        if ctypes.get_errno() != 4:  # EINTR
            raise OSError(ctypes.get_errno(), "waitid")
    wall = time.perf_counter_ns() - start
    usage = RusageInfoV4()
    counted = LIBC.proc_pid_rusage(child.pid, RUSAGE_INFO_V4, ctypes.byref(usage)) == 0
    _, status, ru = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    if child.returncode != 0:
        raise SystemExit(f"{argv} exited {child.returncode}")
    return {
        "wall_ms": round(wall / 1e6, 3),
        "cpu_ms": round((ru.ru_utime + ru.ru_stime) * 1e3, 3),
        "sys_ms": round(ru.ru_stime * 1e3, 3),
        "instr": usage.u64[INSTRUCTIONS] if counted else None,
        "cycles": usage.u64[CYCLES] if counted else None,
    }


def cases(work):
    """(name, argv, cwd, extra env, every-nth-round) for each timed command."""
    head, slowed = f"{work}/bin/meshwork-head", f"{work}/bin/meshwork-slow"
    corpus = f"{work}/corpus"
    commented, plain = f"{corpus}/commented/synth1k", f"{corpus}/plain/synth1k"
    registry = {"MESHWORK_PORTFOLIO": f"{corpus}/portfolio/portfolio"}
    strand = {"MESHWORK_PORTFOLIO": f"{corpus}/strand/portfolio"}
    return [
        ("spin", [f"{work}/bin/spin", "30000000"], corpus, {}, 1),
        ("prime", [head, "prime"], commented, {}, 1),
        ("prime_same", [slowed, "prime"], commented, {"PERF_SLOW": "0"}, 1),
        ("prime_slow1", [slowed, "prime"], commented, {"PERF_SLOW": "1"}, 1),
        ("prime_slow2", [slowed, "prime"], commented, {"PERF_SLOW": "2"}, 1),
        ("ready", [head, "ready"], plain, {}, 1),
        ("portfolio_ready", [head, "portfolio", "ready"], f"{corpus}/portfolio", registry, 1),
        (
            "portfolio_strand",
            [head, "portfolio", "strand", "synth00#s00-root000"],
            f"{corpus}/strand",
            strand,
            1,
        ),
        ("q_pulse", [head, "q", "SELECT * FROM pulse"], plain, {}, 2),
        ("stats", [head, "stats"], plain, {}, 2),
        # No meshwork in it: what the kernel alone charges to open and
        # read the 1,000 task files `ready` has just read.
        ("cat", ["/bin/cat", *sorted(glob.glob(f"{plain}/docs/meshwork/*.md"))], plain, {}, 1),
    ]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("label")
    ap.add_argument("--rounds", type=int, default=49)
    ap.add_argument("--burners", type=int, default=0)
    ap.add_argument("--until-load", type=float, default=0.0)
    args = ap.parse_args()
    work = os.path.abspath(args.work)

    burners = [
        subprocess.Popen(["/usr/bin/yes"], stdout=subprocess.DEVNULL)
        for _ in range(args.burners)
    ]
    try:
        waited = time.time()
        while os.getloadavg()[0] < args.until_load and time.time() - waited < 150:
            time.sleep(2)
        todo = cases(work)
        base = {"PATH": os.environ["PATH"]}
        for _, argv, cwd, extra, _ in todo:  # one unmeasured run of each
            sample(argv, cwd, {**base, "HOME": cwd, **extra})
        began = time.time()
        path = f"{work}/samples.csv"
        fresh = not os.path.exists(path)
        with open(path, "a", newline="") as out:
            rows = csv.DictWriter(out, FIELDS, lineterminator="\n")
            if fresh:
                rows.writeheader()
            for rnd in range(args.rounds):
                load = os.getloadavg()[0]
                for name, argv, cwd, extra, nth in todo:
                    if rnd % nth:
                        continue
                    row = {
                        "label": args.label, "burners": args.burners, "round": rnd,
                        "load": round(load, 1), "case": name,
                        **sample(argv, cwd, {**base, "HOME": cwd, **extra}),
                    }
                    rows.writerow(row)
        print(
            f"{args.label}: {args.rounds} rounds in {time.time() - began:.0f}s, "
            f"{args.burners} burners, load {os.getloadavg()[0]:.1f} at the end",
            file=sys.stderr,
        )
    finally:
        for b in burners:
            b.kill()
        for b in burners:
            b.wait()


if __name__ == "__main__":
    main()
