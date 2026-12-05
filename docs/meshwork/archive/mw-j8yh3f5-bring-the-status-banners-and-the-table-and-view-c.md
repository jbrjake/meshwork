---
id: mw-j8yh3f5
title: "Bring the status banners and the table and view counts in DESIGN, REQUIREMENTS, FORMAT and the build plan up to date"
status: done
category: meta/docs
discovered-from: mw-zg81nwf
verify: "all(lacks docs/DESIGN-meshwork.md /DESIGN PHASE ONLY/, lacks docs/REQUIREMENTS-meshwork.md /DESIGN PHASE ONLY/, lacks docs/PLAN-meshwork-build.md /BUILD NOT AUTHORIZED/, lacks FORMAT.md /computed from the six tables above/)"
docs:
  - docs/DESIGN-meshwork.md
  - FORMAT.md
seq: 46
created: 2026-12-05T18:49Z
parent: mw-zg81nwf
---

Facts the deslop pass read as stale or inconsistent and left alone, because a
style pass does not change what a document claims. Each is checked against the
file on 2026-12-05.

Status banners that describe August:
- `docs/DESIGN-meshwork.md` line 3 and `docs/REQUIREMENTS-meshwork.md` line 3:
  "DESIGN PHASE ONLY — build not authorized".
- `docs/PLAN-meshwork-build.md`: "BUILD NOT AUTHORIZED", above a Position line
  that says M4 is code complete.

Counts that disagree:
- `FORMAT.md` §Projection defines seven tables; §Views says "the six tables
  above". No view in `FORMAT-views.sql` reads `covers`, so six is right and the
  wording is not.
- DESIGN §4 lists six tables without `covers` and says "fourteen views" while
  naming thirteen; §15.13 says thirteen plus `clock`. REQUIREMENTS MW-C1 lists
  five tables.

Plan tense about finished work: DESIGN §7b's "Landing commit: delete
docs/HANDOFF.md", §10 and §11's estimate; DESIGN §13's fixture tree against
`fixtures/` on disk.

REQUIREMENTS: MW-S10 gives the minted line as `handoff` where FORMAT gives
`handoff by <author>`; MW-S12 names the prioritization proposal's key after
bands were rejected; §1 points at a session memory no reader can open.

`docs/reveal-prep.md` plans the v0.5.0 cut; v0.6.0 notes exist. That one is the
director's to restate.

## log
- 2026-12-05T18:49Z created
- 2026-12-05T18:57Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T19:09Z doing→done — verify exit 0 @ 13c7fca+61
