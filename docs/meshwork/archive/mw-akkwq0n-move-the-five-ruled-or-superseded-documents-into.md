---
id: mw-akkwq0n
title: Move the five ruled or superseded documents into docs/archive and index them
parent: mw-zg81nwf
category: meta/docs
seq: 50
verify: "all(absent docs/ASKS-analytics-and-field-study.md, absent docs/FIELD-STUDY-session-transcripts.md, absent docs/PLAN-proposals-implementation.md, absent docs/PROPOSAL-analytics.md, absent docs/PROPOSAL-spec-traceability.md, exists docs/archive/ASKS-analytics-and-field-study.md, exists docs/archive/FIELD-STUDY-session-transcripts.md, exists docs/archive/PLAN-proposals-implementation.md, exists docs/archive/PROPOSAL-analytics.md, exists docs/archive/PROPOSAL-spec-traceability.md, contains docs/archive/README.md ASKS-analytics-and-field-study.md, contains docs/archive/README.md FIELD-STUDY-session-transcripts.md, contains docs/archive/README.md PLAN-proposals-implementation.md, contains docs/archive/README.md PROPOSAL-analytics.md, contains docs/archive/README.md PROPOSAL-spec-traceability.md, contains docs/REQUIREMENTS-meshwork.md archive/PROPOSAL-analytics.md, contains docs/DESIGN-meshwork.md archive/PLAN-proposals-implementation.md)"
docs:
  - docs/archive/README.md
status: done
created: 2026-12-05T18:33Z
---
Each of the five is ruled, shipped or superseded, and nothing live reads it by
path except links this task repoints.

- `git mv` each into `docs/archive/` under the same name. The file's bytes do
  not change, so `git log --follow` stays clean.
- One line per file in `docs/archive/README.md`, in place of `(empty)`.
- Repoint the inbound links from files that stay: `REQUIREMENTS-meshwork.md`
  (§S, §L, §T "argued in"), `DESIGN-meshwork.md` §15, the Position line of
  `PLAN-meshwork-build.md`, `PROPOSAL-citation-pins.md`,
  `CASE-STUDY-sessions-on-0.5.md`, `PROPOSAL-prioritization-evidence.md`, the
  docstring of `scripts/mine_views.py`, and the `docs:` link on the decay task
  (`set <id> --docs <old> <new>`).
- Archived tasks keep the paths they were closed with. Run `lint` after the
  move and fix whatever it newly reports.

## log
- 2026-12-05T18:33Z created
- 2026-12-05T18:33Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T18:49Z doing→done — verify exit 0 @ 13c7fca+40
