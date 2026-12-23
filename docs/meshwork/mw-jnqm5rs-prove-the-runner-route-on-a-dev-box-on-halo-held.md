---
id: mw-jnqm5rs
title: "Prove the runner route on a dev box on halo, held to 8 GiB"
status: open
category: core/verify
needs: [mw-6s5neqs, mw-8v57nrg]
parent: mw-9t3t1d0
verify: "all(exists docs/meshwork/attachments/mw-jnqm5rs/proof.md, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /\\(ubuntu-x86_64-24\\.04\\)$/, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /8 GiB/)"
docs:
  - homelab#docs/using.md#a-place-to-work-a-dev-box
seq: 29
created: 2026-12-23T22:07Z
---

The director, 2026-12-23, in session: "you can set up a homelab agent instance on the halo to test,
the homelab project has docs for you to follow", and then: "make sure your agent instance is only 8
gb".

**What.** The route of mw-6s5neqs, played against a real box and recorded. A dev box on halo, opened
by homelab's `docs/using.md` ("Open a new one": `LAB_OWNER=meshwork lab box new <name>`, commit the
one file alone, push), named by homelab's `docs/names.md` (the next active after `victor` is
`november`). `.cache/runners.toml` in this clone names it, with a command that ships the tree by
rsync and runs the argv over ssh. Then, in a scratch store:

- a `run` with `on=ubuntu-x86_64` closes, and its log line ends `on <name> (ubuntu-x86_64-24.04)`;
- a `run` with `on=macos` beside it runs here;
- with the box down (`lab box down <name>`), the close fails and nothing is built here;
- with the record's version wrong, the close is refused, naming both descriptions.

The record is `proof.md` under this task's attachments: each command and its whole output, and
`lab box ls` showing the box's size. Stop the box when the record is written.

**The size.** A dev box is 16, 32 or 64 GiB: homelab's `site.yaml` (`boxes.dev.sizes_gib`), the
enum in `charts/box/values.schema.json`, and the CPU table in `charts/box/templates/box.yaml`. `lab
box new <name> 8` refuses. No box is opened for this task at another size.

**Not here.** homelab's own runner command (`lab box verify`), which is theirs to build against
the skill reference mw-6s5neqs lands.

## log
- 2026-12-23T22:07Z created
