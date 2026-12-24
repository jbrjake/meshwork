#!/usr/bin/env python3
"""Read a samples file `measure.py` wrote and print the proposal's tables.

    python3 -I scripts/perf-load/report.py <samples.csv> --quiet <label>

A gate takes seven samples of a verb and holds one number from them, so
every statistic here is taken over each window of seven consecutive
samples of a case, and a table shows the lowest and highest window. The
run named by `--quiet` is the one the others are divided by.
"""
import argparse
import csv
import statistics
from collections import defaultdict

REPS = 7
WALL = 1.5  # the baseline rule: over 1.5x the recorded number fails
# Section 7's wall-clock budgets (`tests/suite/perf.rs`), by case.
BUDGET_MS = {
    "prime": 100, "ready": 100, "portfolio_ready": 1000,
    "portfolio_strand": 1000, "q_pulse": 1000, "stats": 1000,
}
# The number a gate would hold: (name, field of a sample, pick from seven).
HELD = [
    ("wall median", "wall_ms", statistics.median),
    ("wall min", "wall_ms", min),
    ("cpu median", "cpu_ms", statistics.median),
    ("cpu min", "cpu_ms", min),
    ("cycles median", "cycles", statistics.median),
    ("instr median", "instr", statistics.median),
    ("instr min", "instr", min),
]


def windows(values, pick):
    """`pick` over every window of seven consecutive samples."""
    return [pick(values[i : i + REPS]) for i in range(len(values) - REPS + 1)]


def load(path):
    runs = defaultdict(lambda: defaultdict(list))
    for row in csv.DictReader(open(path, newline="")):
        for field in ("wall_ms", "cpu_ms", "load"):
            row[field] = float(row[field])
        for field in ("burners", "instr", "cycles"):
            row[field] = int(row[field])
        runs[row["label"]][row["case"]].append(row)
    return runs


def table(head, rows):
    print("| " + " | ".join(head) + " |")
    print("|" + "|".join("---" for _ in head) + "|")
    for row in rows:
        print("| " + " | ".join(str(c) for c in row) + " |")
    print()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("samples")
    ap.add_argument("--quiet", required=True)
    args = ap.parse_args()
    runs = load(args.samples)
    quiet = runs[args.quiet]

    print("## Runs\n")
    rows = []
    for label, by_case in runs.items():
        first = by_case["prime"]
        loads = [r["load"] for r in first]
        rows.append([label, first[0]["burners"], len(first), f"{min(loads)} to {max(loads)}"])
    table(["run", "burners", "rounds", "1-minute load"], rows)

    print("## Samples: median (lowest to highest)\n")
    rows = []
    for label, by_case in runs.items():
        for case, samples in by_case.items():
            cells = [label, case]
            for field, unit in (("wall_ms", 1), ("cpu_ms", 1), ("cycles", 1e6), ("instr", 1e6)):
                v = [s[field] / unit for s in samples]
                cells.append(f"{statistics.median(v):.1f} ({min(v):.1f} to {max(v):.1f})")
            rows.append(cells)
    table(["run", "case", "wall ms", "cpu ms", "cycles M", "instr M"], rows)

    print("## A gate's number over seven samples, as a multiple of the quiet run's median\n")
    print("Each cell is the lowest and the highest window of seven.\n")
    rows = []
    for label, by_case in runs.items():
        for case, samples in by_case.items():
            if case not in quiet:
                continue
            cells = [label, case]
            for _, field, pick in HELD:
                base = statistics.median(s[field] for s in quiet[case])
                w = windows([s[field] for s in samples], pick)
                cells.append(f"{min(w) / base:.2f} to {max(w) / base:.2f}")
            rows.append(cells)
    table(["run", "case"] + [name for name, _, _ in HELD], rows)

    print("## `prime`: a gate's number over seven samples, by run\n")
    print("The lowest and the highest window. Times are ms, counts are millions.\n")
    rows = []
    for name, field, pick in HELD:
        unit = 1 if field.endswith("_ms") else 1e6
        cells = [name]
        for by_case in runs.values():
            w = windows([s[field] for s in by_case["prime"]], pick)
            cells.append(f"{min(w) / unit:.0f} to {max(w) / unit:.0f}")
        rows.append(cells)
    table(["held number"] + list(runs), rows)

    print("## Instructions retired: every sample of every run\n")
    print("Millions. The spread is the highest sample over the lowest.\n")
    every = defaultdict(list)
    for by_case in runs.values():
        for case, samples in by_case.items():
            every[case] += [s["instr"] / 1e6 for s in samples]
    rows = [
        [case, len(v), f"{min(v):.0f}", f"{max(v):.0f}", f"{max(v) / min(v):.2f}"]
        for case, v in every.items()
    ]
    table(["case", "samples", "lowest", "highest", "spread"], rows)

    print("## The budgets and the reference, by run\n")
    print(
        "The reference is its wall median as a multiple of the quiet run's. A verb\n"
        "is the highest wall median of any window, in ms, starred when it is over\n"
        "the budget section 7 holds it to.\n"
    )
    spin_base = statistics.median(s["wall_ms"] for s in quiet["spin"])
    rows = []
    for label, by_case in runs.items():
        ref = windows([s["wall_ms"] for s in by_case["spin"]], statistics.median)
        cells = [label, f"{min(ref) / spin_base:.2f} to {max(ref) / spin_base:.2f}"]
        for case, budget in BUDGET_MS.items():
            top = max(windows([s["wall_ms"] for s in by_case[case]], statistics.median))
            cells.append(f"{top:.0f}{'*' if top >= budget else ''}")
        rows.append(cells)
    table(["run", "reference"] + [f"{c} ({b})" for c, b in BUDGET_MS.items()], rows)

    print("## The two falsifiers on `prime`\n")
    print(
        f"The wall is {WALL}x a baseline, and a baseline is any window of the quiet run.\n"
        "It passes unchanged code under load when the highest unchanged window of\n"
        "any run is under the wall drawn from the lowest quiet window. It fails a\n"
        "slowdown when the slowed binary's lowest quiet window is over the wall\n"
        "drawn from the highest. Times are ms, counts are millions.\n"
    )
    rows = []
    for name, field, pick in HELD:
        unit = 1 if field.endswith("_ms") else 1e6
        base = windows([s[field] for s in quiet["prime"]], pick)
        highest = max(
            max(windows([s[field] for s in by_case["prime"]], pick)) for by_case in runs.values()
        )
        cells = [
            name,
            f"{min(base) / unit:.1f} to {max(base) / unit:.1f}",
            f"{highest / unit:.1f}",
            "yes" if highest <= WALL * min(base) else "no",
        ]
        for slowed in ("prime_slow1", "prime_slow2"):
            lowest = min(windows([s[field] for s in quiet[slowed]], pick))
            cells += [f"{lowest / unit:.1f}", "yes" if lowest > WALL * max(base) else "no"]
        rows.append(cells)
    table(
        [
            "held number", "unchanged, quiet", "unchanged, highest of any run",
            "passes unchanged under load",
            "1 extra load, quiet lowest", "fails it",
            "2 extra loads, quiet lowest", "fails it",
        ],
        rows,
    )


if __name__ == "__main__":
    main()
