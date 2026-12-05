---
id: mw-5t8xt86
title: "Deslop docs/DESIGN-meshwork.md — the same pass, leaving §6's frozen surface, quoted rulings and code untouched"
parent: mw-zg81nwf
category: meta/docs
seq: 70
verify: "all(lacks docs/DESIGN-meshwork.md /never load-bearing/, lacks docs/DESIGN-meshwork.md /a tool, not a product/, lacks docs/DESIGN-meshwork.md /not a review vibe/, lacks docs/DESIGN-meshwork.md /that asymmetry is the point/, lacks docs/DESIGN-meshwork.md /lying quietly/, run cargo test e2e::cli_surface_frozen)"
docs:
  - docs/DESIGN-meshwork.md
status: done
created: 2026-12-05T18:38Z
---
The same pass as FORMAT.md, on the design. Out of bounds: §6 (the CLI surface
`e2e::cli_surface_frozen` holds verbatim), fenced code and SQL, tables of
flags and columns, every heading (tasks link to their anchors), and the
director's words wherever §15 quotes them. The rubric is a comment on the
parent.

## log
- 2026-12-05T18:38Z created
- 2026-12-05T18:39Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T18:49Z doing→done — verify exit 0 @ 13c7fca+40
