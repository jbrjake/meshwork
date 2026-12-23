---
id: mw-dq8tn07
title: "Write runners and `on=` into REQUIREMENTS and DESIGN, with their TRACE rows"
parent: mw-9t3t1d0
category: core/verify
verify: "all(contains docs/REQUIREMENTS-meshwork.md MW-E6, contains docs/REQUIREMENTS-meshwork.md MW-E7, contains docs/DESIGN-meshwork.md /^\\*\\*Runners/, contains docs/TRACE.md MW-E7)"
seq: 21
docs: [docs/DESIGN-meshwork.md#12b-trust-boundary, docs/REQUIREMENTS-meshwork.md]
status: open
created: 2026-12-23T18:30Z
---
The contract before the code. MW-E6 is the platform a `run` asks for; MW-E7 is the clone's runners
and the routing. DESIGN §12b gains a `**Runners` paragraph: the grammar of `on=`, the runner file
and why it is per-clone state (a merged file must never send source to a host), the order, the
refusals, what the binary spawns and reads, and that it still opens no socket. §6's `close`,
`verify`, `start` and `lint` rows say what changes. TRACE carries the rows as `planned`.

State the holes there too: a description is declared, so a box upgraded under a stale one closes
work as the old version; a `run` with no `on=` closes on whatever runner the clone lists first.

## log
- 2026-12-23T18:30Z created
