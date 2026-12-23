---
id: mw-ny9ztnc
title: "Parse `on=` on a `run`, naming a platform, an architecture and a version range"
parent: mw-9t3t1d0
needs: [mw-dq8tn07]
category: core/verify
verify: run cargo test verify_dsl::run_on
seq: 22
docs:
  - src/verify_dsl.rs
status: open
created: 2026-12-23T18:30Z
---
`run on=<platform>[-<arch>[-<range>]] cargo test …`. The token is read by the router and never
reaches the spawned argv. Platform is `macos`, `windows`, `linux`, or a distribution's id. Arch is
`aarch64`, `x86_64` or `any`. A range is `N` (that version and its point releases), `N+` or `N..M`,
dotted numbers, with no `<` or `>`: the text stays free of shell metacharacters. `linux` with a
range is refused, because 24 means nothing across distributions. Malformed text is refused where
it is authored, as every keyword-led verify is. The golden corpus, the `--help` grammar and the
skill's verify block gain the token in the same commit.

## log
- 2026-12-23T18:30Z created
