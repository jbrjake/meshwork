---
id: mw-9t3t1d0
title: "Run a verify on a runner the clone names, matched to the platform the verify asks for"
category: core/verify
answers: homelab#hl-xm1pcjm
verify: children done
seq: 20
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary
status: open
created: 2026-12-23T18:30Z
---
The director, 2026-12-23, in session, on homelab#hl-xm1pcjm and the options put to him: "1, but with
something in there that allows specifying a platform+arch+version-range as part of verify to avoid
letting linux close mac work, and the runner descriptions saying which they are, so meshwork can
detect when a verify needs a platform it doesn't have access to or can run ones when it does have
access".

Option 1, as put to him: a setting in this clone's gitignored state names a program, and `run` is
spawned through it. The binary opens no socket. The program ships the tree and runs the argv
elsewhere. The judge is unchanged (exit 0, `ok. N passed`), and a task never names a machine.

**Why.** In the 7 days to 2026-12-23, 204 closes across the portfolio spawned cargo or a script on
the laptop, and `start` red-checks the same verify. sazed's workaround is shell that names a host
(sazed#sa-g7kw6nb).

**The shape.** This is the session's design; the children hold the detail.

- A `run` may carry `on=<platform>[-<arch>[-<range>]]`: `on=macos`, `on=ubuntu-x86_64-24.04+`.
  `linux` matches any distribution and takes no range.
- `.cache/runners.toml` describes this clone's runners: name, platform, arch, version, command,
  timeout. The machine itself is a runner the binary describes, and it comes last.
- A `run` goes to the first runner whose description satisfies it, and a `run` with no `on=` is
  satisfied by every runner. When none satisfies, it is refused, naming the need and what the clone
  has. When the chosen runner fails, the verify fails and no other runner is tried.
- The log line of a pass that ran elsewhere says where.

**Not in it.** Receipts (verify now, close later). Routing legacy shell. What the runner program
does to ship a tree, which is homelab's.

## log
- 2026-12-23T18:30Z created

## comments
- 2026-12-23T18:37Z [claude (d79f758a-4727-4975-9363-262316184140)] The director, 2026-12-23, in session, on three things this design put to him: "i am good with 1 and 2, and yes we need to get sazed a way to pass manifest".
  
  1 was: a `run` with no `on=` goes to the first runner the clone lists, and no store carries a default platform. 2 was: a runner states its own description before a run, and a mismatch with the clone's file is refused, in the first cut. The third is mw-v6z0rr0.
