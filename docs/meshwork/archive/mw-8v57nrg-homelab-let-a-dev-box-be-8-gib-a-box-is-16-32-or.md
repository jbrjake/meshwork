---
id: mw-8v57nrg
title: "homelab: let a dev box be 8 GiB — a box is 16, 32 or 64, and the director wants the one meshwork's runner test opens held to 8"
status: dropped
category: core/verify
relates: [mw-9t3t1d0]
to: homelab
verify: "all(exists docs/meshwork/attachments/mw-jnqm5rs/proof.md, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /8 GiB/)"
docs:
  - homelab#site.yaml
seq: 28
created: 2026-12-23T22:07Z
---

The director, 2026-12-23, in a meshwork session, on the box that session opens to test verifies on
a runner (meshwork#mw-9t3t1d0, which answers homelab#hl-xm1pcjm): "make sure your agent instance is
only 8 gb".

A dev box cannot be 8 GiB today. Read at homelab 888e7f4:

- `site.yaml`: `boxes.dev.sizes_gib: [16, 32, 64]`
- `charts/box/values.schema.json`: `"size": {"enum": [16, 32, 64]}`
- `charts/box/templates/box.yaml`: the CPU limit is read from a table keyed `16`, `32`, `64`
- `scripts/lab.d/box.sh`: `lab box new <name> 8` refuses, `a box is 16,32,64 GiB, not '8'`

**The ask.** An 8 GiB size for a dev box, with whatever CPU limit sits under 16 GiB's 8. The chart
is the platform's, so it reaches production with a release; the box's own file follows `main`.

**What it is for.** A box that takes a `cargo test` of a small crate, shipped by rsync, to prove
meshwork's runner route. It holds nothing between runs but a build cache.

The check is this repo's: the record of that test shows the box at 8 GiB.

## log
- 2026-12-23T22:07Z created
- 2026-12-24T00:05Z open→dropped — The director, 2026-12-23, in session, told that a dev box is 16, 32 or 64 GiB: "oh yeah sorry use 16". The test box is 16 GiB, and no 8 GiB size is asked of homelab.
