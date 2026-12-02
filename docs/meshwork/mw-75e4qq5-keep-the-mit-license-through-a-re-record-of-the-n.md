---
id: mw-75e4qq5
title: "Keep the MIT license through a re-record of the notes story — replay.sh --rerecord resets the app and the library to day 0, which predates it"
status: open
category: meta/demo
discovered-from: mw-xm4hjdn
verify: contains docs/PLAN-demo-notes.md /[Rr]e-record.*LICENSE/
docs:
  - docs/PLAN-demo-notes.md#the-replay
seq: 320
created: 2026-12-02T16:54Z
---

Found on 2026-12-02 while reading `../meshwork-demo-notes-portfolio/story/replay.sh` for mw-xm4hjdn. Nothing has gone wrong yet: no re-record has run since the license landed.

**The defect.** `story/replay.sh --record --rerecord` force-pushes `main` of the app and the library back to `story/0-day0` (`reset_remote`), then plays the three sessions on top and pushes them. The MIT license (mw-ep4fad2, the owner's ruling of 2026-10-02) landed in both repos as one commit on `main` after the last story tag: `chore(license): license under MIT`, which adds `LICENSE` and `license = "MIT"` in `Cargo.toml`. Neither day-0 tree has a `LICENSE`, and the replay never writes one. So the next re-record leaves two public repos without the license they are published under, and says nothing.

Checked the same day:
- `git ls-tree -r --name-only story/0-day0` lists no `LICENSE` in `meshwork-demo-notes-cli` or `meshwork-demo-notes-sync`; `main` has one in each.
- In each, the only commit on `main` past its last story tag is the license commit.
- `grep -ci license story/replay.sh` prints 0.

**The fix is in the demo portfolio's `story/replay.sh`**, and it is a choice between two shapes:
- `--record` ends by carrying forward what `main` held past the last story tag, so the license commit is replayed on top of `story/3-resolved` and `story/2-answer`; or
- the license becomes part of day 0, which moves the `story/0-day0` tags on two public repos.

The first changes no published tag. Either way `--record` refuses to finish, or `check_recordable` refuses to start, when a re-record would end with a `main` that lacks a file the old `main` had.

`docs/PLAN-demo-notes.md` § The replay says what a re-record does to the license once this is built; the verify reads that line. Prove the fix on scratch clones with `--from` and a local bare remote, never on GitHub.

## log
- 2026-12-02T16:54Z created
