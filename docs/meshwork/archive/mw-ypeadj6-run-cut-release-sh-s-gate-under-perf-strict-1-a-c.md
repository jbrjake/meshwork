---
id: mw-ypeadj6
title: Run cut-release.sh's gate under PERF_STRICT=1 — a cut can tag with a wall-clock budget the gate did not judge
status: dropped
category: core/perf
verify: contains scripts/cut-release.sh PERF_STRICT
docs:
  - docs/DESIGN-meshwork.md#14b-section-7-on-a-loaded-machine
seq: 130
created: 2026-12-24T22:18Z
blocked-reason:
---

Found building mw-cd1zfdy. The director ruled that `--strict` and the pre-release pass take a
wall-clock budget the gate did not judge as a failure, and both now do: `scripts/preflight.sh`
runs the gate under `PERF_STRICT=1`.

`scripts/cut-release.sh` runs the gate too, on the tree it has just stamped, with neither:

    ./verify_meshwork.sh                               # the whole gate — no tag without it green

So a cut can tag with a wall-clock budget not judged, in two ways:

- `scripts/preflight.sh --no-gate` skips the gate with the words "cut-release.sh runs it before
  it tags", and then the cut's gate is the only one the release has.
- The machine is loaded at the cut and was not at the pre-release pass.

The proposal's reason for the ruling (`docs/archive/PROPOSAL-perf-under-load.md` §8.3): a release
"is where hole 1 closes for certain". Hole 1 is a change that only waits, which adds no
instructions and passes on a loaded machine.

The change is one line: `PERF_STRICT=1 ./verify_meshwork.sh` in `scripts/cut-release.sh`, with
its `CLAUDE.md` line. Its cost is the director's to weigh: a cut then refuses on a loaded
machine, as the pre-release pass does now, and this machine is loaded most of the time.

It is his because the release path is his, and the ruling named the pre-release pass and not
the cut.

## log
- 2026-12-24T22:18Z created
- 2026-12-24T22:18Z open→blocked — a question for the director: scripts/cut-release.sh runs the gate without PERF_STRICT=1, so a cut made after 'preflight.sh --no-gate', or on a machine loaded since the pre-release pass, can tag with a wall-clock budget not judged. Should the cut's gate run under PERF_STRICT=1 too? The cost: a cut then refuses on a loaded machine, as the pre-release pass now does.
- 2026-12-24T22:22Z blocked→open — director answered
- 2026-12-24T22:23Z open→dropped — the director answered no: the cut's gate runs as it does, without PERF_STRICT=1

## comments
- 2026-12-24T22:22Z [claude (a2fc46f7-5410-43ba-b162-4fad57782e8e)] director, asked "scripts/cut-release.sh runs the gate without PERF_STRICT=1, so a cut made after 'preflight.sh --no-gate', or on a machine loaded since the pre-release pass, can tag with a wall-clock budget not judged. Should the cut's gate run under PERF_STRICT=1 too? The cost: a cut then refuses on a loaded machine, as the pre-release pass now does.": "no"
