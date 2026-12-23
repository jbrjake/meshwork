---
id: mw-60w3cx3
title: Describe the clone's runners and match one to a `run`
parent: mw-9t3t1d0
needs: [mw-dq8tn07]
category: core/verify
verify: "run cargo test runner::"
seq: 23
docs:
  - src/trust.rs
status: open
created: 2026-12-23T18:30Z
---
A model module. `.cache/runners.toml`, read by the binary's TOML parser: each runner has a name, a
platform, an arch, a version, a command (an argv array) and a timeout. A file that does not parse,
a missing field or two runners under one name is refused whenever a `run` would be routed, never
skipped. The machine describes itself from the binary's own constants and the system's version
file, with no process spawned, and comes last under the name `here`. The match: the first runner,
in file order, whose description satisfies the `on=`; `MESHWORK_RUNNER=<name>` narrows the choice
to one, which must still satisfy it.

## log
- 2026-12-23T18:30Z created
