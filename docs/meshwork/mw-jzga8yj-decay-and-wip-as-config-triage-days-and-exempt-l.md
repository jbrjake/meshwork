---
id: mw-jzga8yj
title: Decay and WIP as config — triage_days and exempt_labels, the wip cap, open-decayed and wip-over-cap, the headline line
category: capability/rank
needs: [mw-bwwd75h, mw-ryd25rq, mw-v4d2hwt]
seq: 630
verify: run cargo test lint::open_decayed
docs:
  - docs/pending/PROPOSAL-prioritization.md#§-5-requirements
  - docs/archive/PROPOSAL-analytics.md#§-4-10-flow
status: blocked
created: 2026-09-07T16:32Z
blocked-reason: a question for the director
director-question: "What survives of decay and WIP once the rubric is ruled? [decay] triage_days already shipped on 2026-11-18 (mw-4tkwvdh). The WIP cap and exempt_labels would add more per-repo config, which the director objected to on 2026-09-20."
relates: [mw-ex5x0y2]
---
`[decay] triage_days` (14) and `exempt_labels` (`owner`); `[wip] cap`. The pulse's queue line
reads them; the headline's first line reads `doing 10 (cap 3 — OVER)` when capped; `lint` warns
`open-decayed` per task past the age and `wip-over-cap`. Nothing is blocked by any of it. The
hazard table is the `hazard` view; the fixture with the known survival curve pins the fit.
MW-R10, R12–R14.

## log
- 2026-09-07T16:32Z created
- 2026-12-02T15:39Z open→blocked — a question for the owner: What survives of decay and WIP once the rubric is ruled? [decay] triage_days already shipped on 2026-11-18 (mw-4tkwvdh). The WIP cap and exempt_labels would add more per-repo config, which the owner objected to on 2026-09-20.

## comments
- 2026-12-24T21:54Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] Put to the director in session on 2026-12-24 beside the rubric question on mw-ex5x0y2. His reply to both: "i'm not answering right now ... leave them." The question stays held as it is.
