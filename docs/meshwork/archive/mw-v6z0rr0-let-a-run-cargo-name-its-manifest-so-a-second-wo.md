---
id: mw-v6z0rr0
title: "Let a `run cargo` name its manifest, so a second workspace's tests need no shell"
status: done
category: core/verify
parent: mw-9t3t1d0
verify: run cargo test verify_dsl::manifest
docs:
  - src/verify_dsl.rs
seq: 26
created: 2026-12-23T18:37Z
---

The director, 2026-12-23, in session: "yes we need to get sazed a way to pass manifest".

**Why.** Only a DSL `run` is routed to a runner; legacy shell runs on the machine. Of sazed's 207
shell verifies filed in the 30 days to 2026-12-23, 176 are shell for one reason: they carry
`--manifest-path`, which the grammar cannot spell. sazed is the repo with the box.

**What.** `run cargo test manifest=crates/x/Cargo.toml target=all filter`, spelled by the executor
as `--manifest-path=<path>` in one argv element, as `package=` and `target=` are. The path is
repo-relative and confined like every DSL path, names a file called `Cargo.toml`, and a value that
leads with a dash is refused at parse. The golden corpus, the `--help` grammar and the skill's
verify block gain it in the same commit.

**Left as shell.** `--lib`, `-- --ignored` and a grep for an exact count. Count them in sazed's
store before the grammar grows again.

## log
- 2026-12-23T18:37Z created
- 2026-12-23T22:25Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-23T22:41Z doing→done — verify exit 0 @ baa649a+3
