---
id: mw-m5sb9an
title: "Deslop docs/REQUIREMENTS-meshwork.md — the same pass, leaving every MW id, its MUST and the §3 fence as they bind"
parent: mw-zg81nwf
category: meta/docs
seq: 80
verify: "all(lacks docs/REQUIREMENTS-meshwork.md /Work is a graph, not a list/, lacks docs/REQUIREMENTS-meshwork.md /not a review vibe/, lacks docs/REQUIREMENTS-meshwork.md /a claim is a string, not a lock/)"
docs:
  - docs/REQUIREMENTS-meshwork.md
status: done
created: 2026-12-05T18:38Z
---
The same pass as FORMAT.md, on the requirements. The gate reads `MW-<id>
(MUST)` out of this file and matches each against `docs/TRACE.md`, so ids,
their MUST/SHOULD words and the headings stay byte for byte; §3's non-goals
change only by a director ruling, so the pass touches their wording and never
what they exclude. The rubric is a comment on the parent.

## log
- 2026-12-05T18:38Z created
- 2026-12-05T18:39Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T18:49Z doing→done — verify exit 0 @ 13c7fca+40
