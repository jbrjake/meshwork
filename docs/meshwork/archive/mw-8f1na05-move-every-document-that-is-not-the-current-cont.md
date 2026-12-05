---
id: mw-8f1na05
title: "Move every document that is not the current contract out of the docs root — proposals waiting on a ruling, studies, measurements, the demo plan and the reveal checklist"
parent: mw-zg81nwf
category: meta/docs
seq: 42
verify: "all(absent docs/PROPOSAL-prioritization.md, absent docs/PROPOSAL-prioritization-evidence.md, absent docs/SPIKE-prioritization-rubric.md, absent docs/cost-baseline.md, absent docs/setup-cost-matrix.md, absent docs/PROPOSAL-citation-pins.md, absent docs/CASE-STUDY-sessions-on-0.5.md, absent docs/bench-startup.md, absent docs/PLAN-demo-notes.md, absent docs/reveal-prep.md, exists docs/archive/SPIKE-prioritization-rubric.md, exists docs/archive/PROPOSAL-citation-pins.md, contains docs/archive/README.md reveal-prep.md)"
docs:
  - docs/archive/README.md
status: done
created: 2026-12-05T18:57Z
---
The director, 2026-12-05, on the first pass: "why are you leaving these files
behind in root when i told you not to, just because they have active
questions? they DON'T MAKE SENSE as root docs JUST BECAUSE you're waiting on
me to decide something!"

The root of `docs/` holds what is important and kept current: the design, the
requirements, the trace, the build plan, the baseline, `portfolios.md`, the
release notes and the store. A proposal is not that while it waits on a
ruling, and neither is a study, a dated measurement, an executed plan or a
checklist for a decision that has not been called. Each moves to
`docs/archive/` with an index line that says what it is and whether it still
waits on the director. The miners that write the two cost documents write
them there; every link from a file that stays, and every live task's `docs:`
link, is repointed.

## log
- 2026-12-05T18:57Z created
- 2026-12-05T18:58Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T19:09Z doing→done — verify exit 0 @ 13c7fca+61
