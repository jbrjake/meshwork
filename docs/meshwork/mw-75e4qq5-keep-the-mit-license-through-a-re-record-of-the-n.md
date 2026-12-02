---
id: mw-75e4qq5
title: "Commit the MIT license at the start of every notes-story replay, before Beat 1 — day 0 has none, so the story plays unlicensed"
status: open
category: meta/demo
discovered-from: mw-xm4hjdn
verify: "contains docs/PLAN-demo-notes.md /chore.license.: license under MIT/"
docs:
  - docs/PLAN-demo-notes.md#the-replay
seq: 172
created: 2026-12-02T16:54Z
parent: mw-pgdgnfm
needs: [mw-ayq2fsh]
---

The owner, 2026-12-02, in session: "add it before the replay. i'm not sure why the replay can't
start with applying the license."

The replay starts every run from `story/0-day0` in the app and the library, and neither day-0
tree has the MIT license (mw-ep4fad2): `LICENSE` and `license = "MIT"` in `Cargo.toml` live only
in one commit on each `main` past the last story tag (`4eec8ef` in meshwork-demo-notes-cli,
`4f6592d` in meshwork-demo-notes-sync). `replay.sh` never writes them, so what the replay plays is
unlicensed.

**The fix.** Once setup has checked out `story/0-day0`, and before Beat 1, the replay commits the
license in the app and the library as `chore(license): license under MIT`, in every mode.
`docs/PLAN-demo-notes.md` § The replay names the step; the verify reads it.

One catch: patch `2b-sync-hlc` bumps the library's version with `publish = false` as trailing
context, and the license line sits just above it, so `git apply` refuses 2b over the license.
Re-cut 2b on top of it. `3a`'s `Cargo.toml` hunk only shifts a line, which `git apply` tolerates.

Prove it with a local replay on scratch clones (`--from`), which pushes nothing: after Beat 3,
each clone's `main` has `LICENSE` and the MIT line.

## log
- 2026-12-02T16:54Z created
