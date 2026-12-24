---
id: mw-jnqm5rs
title: Prove the runner route on a dev box on halo
status: open
category: core/verify
needs: [mw-6s5neqs]
parent: mw-9t3t1d0
verify: "all(exists docs/meshwork/attachments/mw-jnqm5rs/proof.md, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /\\(ubuntu-x86_64-24\\.04\\)$/, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /16 GiB/)"
docs:
  - homelab#docs/using.md#a-place-to-work-a-dev-box
seq: 29
created: 2026-12-23T22:07Z
---

The director, 2026-12-23, in session: "you can set up a homelab agent instance on the halo to test,
the homelab project has docs for you to follow". On its size he first said "make sure your agent
instance is only 8 gb", and, told that a dev box is 16, 32 or 64 GiB: "oh yeah sorry use 16".

**What.** The route of mw-6s5neqs, played against a real box and recorded. A dev box on halo, opened
by homelab's `docs/using.md` ("Open a new one": `LAB_OWNER=meshwork lab box new <name>`, commit the
one file alone, push), named by homelab's `docs/names.md` (the next active after `victor` is
`november`), at 16 GiB. `.cache/runners.toml` in a scratch clone names it, with a command that
ships the tree by rsync and runs the argv over ssh. Then, in that scratch store:

- a `run` with `on=ubuntu-x86_64` closes, and its log line ends `on <name> (ubuntu-x86_64-24.04)`;
- a `run` with `on=macos` beside it runs here;
- with the box down (`lab box down <name>`), the close fails and nothing is built here;
- with the record's version wrong, the close is refused, naming both descriptions.

The record is `proof.md` under this task's attachments: each command and its whole output, and
`lab box ls` showing the box's size. Stop the box when the record is written.

**Not here.** homelab's own runner command (`lab box verify`), which is theirs to build against
the skill reference mw-6s5neqs lands.

## log
- 2026-12-23T22:07Z created
