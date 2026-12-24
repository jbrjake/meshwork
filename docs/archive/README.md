# Archive index

Documents that are finished: proposals that were ruled, studies, plans that have run and dated measurements. One line per file. A document here is a record of the day it was written; the current contract is `FORMAT.md`, `../DESIGN-meshwork.md` and `../REQUIREMENTS-meshwork.md`, and a document that still waits on the director is in `../pending/`. Nothing here is deleted.

Ruled, shipped or superseded:

- `ASKS-analytics-and-field-study.md`: requests from the first third-party reader to the analytics and field-study lanes, written 2026-09-07.
- `CASE-STUDY-sessions-on-0.5.md`: what the director still had to type on 0.5.x, from 585 sessions. Its status line says which of its ideas are filed as tasks.
- `FIELD-STUDY-session-transcripts.md`: how agents used meshwork through v0.4.0, from the session transcripts of 2026-08-04 to 2026-09-06.
- `PLAN-demo-notes.md`: the plan the full demo was built from: the story, the three repos and the beats. The demo is the three public repos `scripts/demo-full.sh` clones.
- `PLAN-proposals-implementation.md`: the queue built from the six proposal documents, written 2026-09-07; §3 is the ledger of the director's rulings on them.
- `PROPOSAL-analytics.md`: the derived projection and `stats`, written 2026-09-06; REQUIREMENTS §S is what was ruled in.
- `REVIEW-v0.6.0.md`: the adversarial review of the v0.6.0 release, written 2026-12-06: 5 critical findings, 13 logic, 6 sloppy, every one fixed. `meshwork tree mw-t3v897v` lists the task for each.
- `PROPOSAL-perf-under-load.md`: a number gate section 7 can hold while other work loads the machine, written 2026-12-24 with the measurements in `scripts/perf-load/`; ruled in the same day: instruction counts held at 1.5x their baseline, and a wall-clock budget not judged on a loaded machine.
- `PROPOSAL-program-read.md`: one read of work that crosses stores, written 2026-12-24 with the measurements in `scripts/program/`; ruled in as `portfolio strand`, and REQUIREMENTS MW-M8 is what was ruled in.
- `PROPOSAL-spec-traceability.md`: `covers:` and the spec verbs, written 2026-08-14; REQUIREMENTS §T is what was ruled in.

Measurements:

- `bench-startup.md`: what `meshwork ready` costs beyond process start at 1K tasks, measured 2026-08-19. `cargo bench --bench startup` is the method.
- `cost-baseline.md`: tokens per session and per task by category, data through 2026-09-08. Written by `scripts/mine_cost.py`.
- `setup-cost-matrix.md`: what it costs an agent to switch context, data through 2026-08-17. Written by `scripts/mine_setup_cost.py`.
- `FIELD-STUDY-adoption-by-version.md`: every adopter session against the release line its repo had pinned, data through 2026-12-24: the mechanics, what the director typed, the cost of a closed task and the tracker's share of context, line by line from before meshwork to 0.6. Its tables are printed by `scripts/survey/versions.py`.
