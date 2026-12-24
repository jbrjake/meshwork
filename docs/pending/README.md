# Pending index

Documents that wait on a decision of the director. One line per file, with the decision it waits on. When the decision is made, the document moves to `../archive/` and what was ruled in is written into `FORMAT.md`, `../DESIGN-meshwork.md` or `../REQUIREMENTS-meshwork.md`.

- `PROPOSAL-citation-pins.md`: a `docs:` link that names a clause pins itself, written 2026-12-05. Waits on a ruling; it is unscheduled.
- `PROPOSAL-perf-under-load.md`: a number gate section 7 can hold while other work loads the machine, measured 2026-12-24 with `scripts/perf-load/`. Waits on a ruling: whether the gate holds instruction counts at 1.5x their baseline, and what a wall-clock budget does on a loaded machine.
- `PROPOSAL-prioritization.md`: layered routing over a computed floor, written 2026-09-01. Its bands were rejected on 2026-09-20. Waits on which rubric replaces them.
- `PROPOSAL-prioritization-evidence.md`: the evidence companion to it: the scheduling theory checked against primary sources, the prior art and the baseline. Moves with it.
- `SPIKE-prioritization-rubric.md`: every candidate dimension of a task rank measured on nine stores on 2026-09-21, and a declared-weight rubric, the candidate to replace bands. Waits on that ruling, and on what survives of decay and WIP once it is made.
- `reveal-prep.md`: the checklist for announcing meshwork. Waits on the director calling the announcement.
