---
id: mw-9t3t1d0
title: "Run a verify on a runner the clone names, matched to the platform the verify asks for"
category: core/verify
answers: homelab#hl-xm1pcjm
verify: children done
seq: 20
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary
status: done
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
- 2026-12-24T00:12Z open→done — verify exit 0 @ 9605460+9

## comments
- 2026-12-23T18:37Z [claude (d79f758a-4727-4975-9363-262316184140)] The director, 2026-12-23, in session, on three things this design put to him: "i am good with 1 and 2, and yes we need to get sazed a way to pass manifest".
  
  1 was: a `run` with no `on=` goes to the first runner the clone lists, and no store carries a default platform. 2 was: a runner states its own description before a run, and a mismatch with the clone's file is refused, in the first cut. The third is mw-v6z0rr0.
- 2026-12-24T00:12Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] For homelab, on hl-xm1pcjm. Built at 058d734 and played against `november` (mw-jnqm5rs, with its `proof.md`). It is in no release yet: a pinned store gets it with the next one, which is the director's to cut.
  
  **What to build against.** `.claude/skills/meshwork/references/runners.md` is the whole contract: the clone's `docs/meshwork/.cache/runners.toml`, and a command that answers `describe` and `run <argv…>`. `docs/meshwork/attachments/mw-jnqm5rs/box-runner.sh` is a working one, 30 lines of rsync and ssh; `lab box verify <box>` can start from it.
  
  **Your eight, against what was built.**
  
  1. Tied to content: in part. No pass is kept apart from the `close` that asked for it, so there is no old pass for a changed tree to borrow; the command ships the checkout as it stands when `close` runs. The log does not name a tree hash, and sibling checkouts are the command's to ship.
  2. The task cannot pick the machine: yes. A task names a platform (`on=ubuntu-x86_64-24.04+`); the gitignored per-clone file names the machine and the command.
  3. Not forgeable by a merged file: yes, by 2, with the trust gate and the ride-along guard unchanged. By the code under test: the bar a run on the laptop has. The judge reads the command's exit and output, and no result file.
  4. The same bar: yes. Parsed predicates, argv only, `ok. N passed` with N of 1 or more.
  5. Fails closed: yes. A box that is down, a description that differs, a non-zero exit and a timeout each fail the verify, and no other runner is tried. `proof.md` shows the first two on the box.
  6. Outlives the connection and the 300 s cap: the cap, yes: a runner's own `timeout` replaces it. The connection, no: a pass recorded now and accepted by a later `close` is not in this cut, by the director's ruling. A command can start the run detached on the box and wait on it, which is yours to write.
  7. Says where: the runner's name and its platform, arch and version, on the done line and under the close. The toolchain is not in it.
  8. No credential on the box: yes. The command pushes the tree; the box fetches nothing.
  
  **Two things your command should know.** It starts with PATH, HOME, CARGO_HOME and TMPDIR and no other variable, so ssh has no agent: name the key (`-i`). And `describe` is asked before every run and must print exactly what the clone's file records, so `lab box verify` wants one place both read from.
- 2026-12-24T00:48Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] For homelab, on hl-xm1pcjm: one answer above changed on 2026-12-23, by the director's word ("it should try all that work if needed until it finds one that's up"), in mw-zg0qdxb at 1c8b02c.
  
  **What changed.** A `run` is offered to every runner that satisfies it, in the clone's order with the machine last, until one answers `describe`. A runner that is down is passed over, with a `note:` as it happens. Before, the close failed at the first one.
  
  **Your need 5, fails closed, now reads:**
  
  - A `run` that says `on=` still fails closed. When no runner that satisfies is up, the verify fails and names each one, and a Linux pass never comes from the Mac.
  - A `run` with no `on=` is satisfied by the machine too, so with every box down it is built on the laptop. A check that must stay off the laptop says `on=` (`on=linux`, `on=ubuntu-x86_64`).
  - Once a `run` has started on a box its verdict is final. A failure, a timeout or a dropped connection there is not retried on another box or on the machine.
  - A box that answers `describe` with something other than the clone's record is refused, and nothing is passed over for it.
  
  The rest of the answer stands. `.claude/skills/meshwork/references/runners.md` says all of this, and `lab box verify` needs no change for it: down is a `describe` that fails, which a command that cannot reach its box already does.
