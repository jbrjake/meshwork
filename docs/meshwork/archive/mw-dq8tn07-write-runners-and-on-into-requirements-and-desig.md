---
id: mw-dq8tn07
title: "Write runners and `on=` into REQUIREMENTS and DESIGN, with their TRACE rows"
parent: mw-9t3t1d0
category: core/verify
verify: "all(contains docs/REQUIREMENTS-meshwork.md MW-E6, contains docs/REQUIREMENTS-meshwork.md MW-E7, contains docs/DESIGN-meshwork.md /^\\*\\*Runners/, contains docs/TRACE.md MW-E7)"
seq: 21
docs: [docs/DESIGN-meshwork.md#12b-trust-boundary, docs/REQUIREMENTS-meshwork.md]
status: done
created: 2026-12-23T18:30Z
---

The contract before the code. MW-E6 is the platform a `run` asks for; MW-E7 is the clone's runners
and the routing. DESIGN §12b gains a `**Runners` paragraph: the grammar of `on=`, the runner file
and why it is per-clone state (a merged file must never send source to a host), the order, the two
calls a runner command answers, the refusals, and that the binary still opens no socket. §6's
`close`, `verify`, `start` and `lint` rows say what changes. TRACE carries the rows as `planned`.

Two rulings of 2026-12-23 are part of it (the comment on the umbrella quotes them): a `run` with no
`on=` goes to the first runner the clone lists, with no per-store default; and a runner states its
own description before a run, a mismatch with the clone's file being refused.

§12b calls `cargo` a runner. A runner is now a place a `run` executes, so `cargo` there is the
`run`'s tool.

## log
- 2026-12-23T18:30Z created
- 2026-12-23T18:31Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:31Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:32Z handoff by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:37Z open→doing — claimed by claude (d79f758a-4727-4975-9363-262316184140)
- 2026-12-23T18:42Z doing→done — verify exit 0 @ 46d278e+7
