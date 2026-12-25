---
id: mw-9z78yv8
title: "Refuse a `.cache` file that git tracks — a merged runners.toml is spawned with no approval and its printed pass closes tasks, and trusted-verifies has the same hole on v0.6.0"
parent: mw-vzd5c00
category: core/verify
seq: 10
verify: run cargo test e2e::merged_cache_file
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: done
created: 2026-12-25T15:20Z
relates: [mw-zfmkg83]
---
A file under `docs/meshwork/.cache/` that git tracks is read as this clone's own
state. `.cache/.gitignore` (`*`, `!.gitignore`) stops `git add`, never `git add
-f`, and a tracked file is checked out by a merge whatever the ignore says.
Nothing in the binary asks git whether the file is tracked.

**runners.toml, new since v0.6.0.** `runner::load` (src/runner.rs:218) reads
whatever is on disk. A branch that force-adds one file,
`docs/meshwork/.cache/runners.toml`, with `command = ["<any program>"]`, merged
`--no-ff` into a clone with no `MESHWORK_TRUST`: `verify` and `close` of the
clone's own `run cargo test …` task spawn that program (`describe`, then `run
cargo test …`), and its printed `test result: ok. 1 passed` closes the task —
`open→done (verify exit 0)`, `ran on helpful (ubuntu-x86_64-24.04)`. `start`'s
red-check spawns it too. `lint` exits 0 and names nothing. The module's first
lines say a merged file must never choose where the tree is sent.

**trusted-verifies, the same guard, on v0.6.0 too.** A branch that files a task
with a legacy shell verify and force-adds `.cache/trusted-verifies` carrying its
own `id<TAB>text` record arrives approved: `start` ran the shell text with no
`--approve` and no `MESHWORK_TRUST`, on HEAD and on the v0.6.0 release binary.

**Done when** a `.cache` file git tracks is never honored: `runner::load` and
`trust::is_approved` refuse it, naming `git rm --cached <path>`; `lint` reports
it as an error; and tests named `e2e::merged_cache_file_*` hold both files —
each force-added on a branch and merged, then `verify`, `close` and `start`
shown to spawn nothing. A clone's own untracked file works as it does now.

## log
- 2026-12-25T15:20Z created
- 2026-12-25T15:21Z handoff by claude (0c1ea98b-2a0d-496b-81ee-7211077ae59c)
- 2026-12-25T16:08Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T16:33Z doing→done — verify exit 0 @ b60b50f+1

## comments
- 2026-12-25T16:33Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built as filed, with two departures from the body. Both are in DESIGN §12b, "The boundary".
  
  **The question is put to the filesystem, never to git by name.** The body asks for `git ls-files` on the path. On this machine (APFS) `RUNNERS.TOML`, `docs/me\u{17f}hwork/.cache/runners.toml` (a long s) and `meshwor\u{212a}` (a Kelvin sign) all open the file the binary reads, and git holds each as a path of its own, so a branch that force-adds the file under another spelling passes a check by name. Re-run before the fix: `RUNNERS.TOML`, merged, was spawned (`describe`, `run`) and closed the clone's task. `provenance::clone_own` lists every tracked path and holds each one's directory entry (device and inode) against the entries on the way from the repo root to the file, which also refuses a tracked link or submodule standing where `.cache/` should be.
  
  **The refusal names `git rm <path>`, where the body says `git rm --cached`.** `--cached` leaves the merged bytes on disk, untracked, and they are then read as the clone's own: `e2e::merged_cache_file_runners_route_nothing` ends by doing exactly that and the stub is spawned. A merge cannot overwrite an untracked file, so a tracked one is never the clone's own content, and deleting it loses nothing of the clone's.
  
  What a session sees: `close` and `verify` refuse (`… is not read, and no run is routed: git tracks it, so it came by a commit and is not this clone's own — `git rm …` removes it`); `start` skips its red-check with the same words; a tracked ledger approves nothing and `close --approve` records nothing into it; `lint` reports `cache-tracked`, an error, once per file. `add --verify` warns and writes.
  
  Where git cannot answer (no repository, a repository it refuses to read) the file is not read. The library tests that kept a ledger in a bare tempdir now `git init` it.
  
  Not verified: the `cfg(not(unix))` arm (identity by `same-file`'s handle) was type-checked in a scratch crate on macOS and has not been compiled for Windows. The release workflow and `warm-cache` are where it first is.
  
  Not done here, and outside this task: `session-ledger` and the upstream bookmark in `.cache/` are read without the check. Neither is acted on by anything that spawns.
  
  Mutation-tested, each caught by the test named: the route's steps dropped (`behind_a_tracked_link`); names compared in place of entries (`under_another_spelling`); the link's end dropped (`ride_along::clone_own_refuses_a_link_to_a_file_git_tracks`); `record_approval` writing into a tracked ledger, and the refusal's last line dropped (`approvals_approve_nothing`); lint's one-finding rule dropped (`runners_route_nothing`).
