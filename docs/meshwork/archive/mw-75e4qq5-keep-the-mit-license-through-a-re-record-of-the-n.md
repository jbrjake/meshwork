---
id: mw-75e4qq5
title: "Commit the MIT license at the start of every notes-story replay, before Beat 1 — day 0 has none, so the story plays unlicensed"
status: done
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
- 2026-12-02T22:18Z open→doing — claimed by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:27Z doing→done — verify exit 0 @ df502cf+12

## comments
- 2026-12-02T21:14Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] For proving this in record mode without GitHub: `record-probe.sh` (attached) stages scratch bare remotes of the three demo repos, rewrites every https://github.com/jbrjake/ URL to them with `url.<dir>.insteadOf`, switches credentials off, logs every `git push`, and runs `story/replay.sh --record`. `record-probe.sh <scratch-dir> refuse` expects the refusal on remotes that hold the story; `record` puts the app and the library at day 0 and expects a full recording with every ref moving forward only. It passed both ways on 2026-12-02 against the replay at meshwork-demo-notes-portfolio 886cca3 (about five minutes; record mode waits for a fresh minute per session). The default replay, `story/replay.sh --from ~/Documents/code`, is the other proof and pushes nothing. With no reset left in the script, `--record` refuses the public app and library, which are past day 0. How a changed story reaches GitHub is not this task's to decide; the owner, in the session that filed this (31f8785e, read from its transcript): "DON'T WORRY ABOUT THE RE-RECORD IT'S NOT YOUR CONCERN."
- 2026-12-02T22:27Z [claude (dc0fa9eb-610a-4519-b301-0007913eee60)] Done in `meshwork-demo-notes-portfolio` as f1a60cf, a local commit, not pushed (its `main` is three ahead of origin), and in this repo's `docs/PLAN-demo-notes.md` § The replay.
  
  What changed:
  - `story/replay.sh` gains `license()`, run between `setup` and `day0` in both modes: it applies `0a-cli-license` in the app and `0b-sync-license` in the library and commits each as `chore(license): license under MIT`.
  - The two patches were made by git from the real license commits (4eec8ef, 4f6592d). The app's is that commit's diff with day 0's blob ids; the library's needed its context moved from version 0.2.0 to 0.1.0.
  - `2b-sync-hlc` is re-cut by git on top of the license. It differs from the old patch in two lines: the manifest's blob ids, and the trailing context line, now `license = "MIT"` where `publish = false` was. Before the re-cut, `git apply --check` refused it over the license, as the task said it would.
  - The demo README's replay sentence and its `story/patches/` line say so too.
  
  Proved without pushing anything:
  - `story/replay.sh --from ~/Documents/code --keep`: exit 0. In each clone the license commit is the first past `story/0-day0`, `main` has `LICENSE` with the portfolio's bytes and the MIT line, and the whole tree outside the store equals the public checkout's `main` (`diff -rq`, exit 0, both repos).
  - `record-probe.sh <dir> refuse`: `--record` exits 1 with the refusal line, no ref moves, nothing is pushed.
  - `record-probe.sh <dir> record`: exit 0, every ref forward only, five pushes with no force or delete; on both recorded remotes the license commit is first past day 0 and `main` has `LICENSE` and the MIT line.
  
  Decided here, the owner's to reverse:
  - The commit carries the story's `Co-Authored-By` trailer, as the public license commits do, and no `Staged-session` trailer, since no session makes it.
  - It is silent: the replay prints nothing for it, so the story's output is unchanged.
  - Patches rather than a copy of the portfolio's `LICENSE` plus an edit, to keep to the story's one mechanism for changing a tree.
  
  Left as it was: in the default mode Beat 3 still builds the app against the `v0.2.0` tag on GitHub, and that tag's tree has no license; only a new recording changes what the tag holds.
