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
status: done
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
- 2026-12-23T22:41Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-23T22:53Z doing→done — verify exit 0 @ 2a8f630+1

## comments
- 2026-12-23T22:53Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] Closed at 2a8f630 on a green gate. Three things the model settled that the task's body left open:
  
  - `N..M` takes the point releases of its last end, as `N` alone does: `22..24` takes 24.04. Read literally, "both ends in" left 24.04 out of `22..24`. DESIGN §12b says it now.
  - A refused file prints the TOML parser's whole report. Its one-line message does not name the key when a value has the wrong type (`command = "lab box verify"`), and the quoted line does.
  - TRACE's MW-E6 row stays `planned`, though all three of its tests exist and pass. No `run` that carries `on=` can pass until mw-6s5neqs routes one, so the row flips there with MW-E7's.
  
  `here` on this machine reads `macos-aarch64` and the `ProductVersion` of `SystemVersion.plist`. The Linux half (`os-release`) is proven on text only: no test ran on a Linux machine.
