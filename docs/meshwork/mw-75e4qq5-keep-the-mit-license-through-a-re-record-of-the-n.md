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
attachments: [attachments/mw-75e4qq5/record-probe.sh]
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

## comments
- 2026-12-02T21:14Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] For proving this in record mode without GitHub: `record-probe.sh` (attached) stages scratch bare remotes of the three demo repos, rewrites every https://github.com/jbrjake/ URL to them with `url.<dir>.insteadOf`, switches credentials off, logs every `git push`, and runs `story/replay.sh --record`. `record-probe.sh <scratch-dir> refuse` expects the refusal on remotes that hold the story; `record` puts the app and the library at day 0 and expects a full recording with every ref moving forward only. It passed both ways on 2026-12-02 against the replay at meshwork-demo-notes-portfolio 886cca3 (about five minutes; record mode waits for a fresh minute per session). The default replay, `story/replay.sh --from ~/Documents/code`, is the other proof and pushes nothing. With no reset left in the script, `--record` refuses the public app and library, which are past day 0. How a changed story reaches GitHub is not this task's to decide; the owner, in the session that filed this (31f8785e, read from its transcript): "DON'T WORRY ABOUT THE RE-RECORD IT'S NOT YOUR CONCERN."
