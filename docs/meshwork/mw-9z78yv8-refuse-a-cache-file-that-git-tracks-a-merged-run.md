---
id: mw-9z78yv8
title: "Refuse a `.cache` file that git tracks — a merged runners.toml is spawned with no approval and its printed pass closes tasks, and trusted-verifies has the same hole on v0.6.0"
parent: mw-vzd5c00
category: core/verify
seq: 10
verify: run cargo test e2e::merged_cache_file
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: open
created: 2026-12-25T15:20Z
relates: [mw-zfmkg83]
handoff: | # 2026-12-25T15:21Z claude (0c1ea98b-2a0d-496b-81ee-7211077ae59c)
  Filed by a review of the changes since v0.6.0, at 7b3db06: the umbrella
  mw-vzd5c00 and eight children at seq 10 to 80. Nothing is built; every
  verify
  names tests that do not exist yet.
  
  This task and mw-zfmkg83 are the two unapproved-execution paths, and
  they share
  a cause: `src/provenance.rs` reads every path under `docs/meshwork/` as
  store.
  Read both bodies before fixing either.
  
  The probes that reproduced them were in a session scratch directory and
  are
  gone. Each body carries the steps, and the shape is one: a victim repo
  with
  `init` committed, a branch that `git add -f`s the file, `git merge
  --no-ff`,
  then `start`, `verify` and `close` with `MESHWORK_TRUST` unset. The
  suite's
  `meshwork()` helper sets `MESHWORK_TRUST=1`; `e2e_verify_trust.rs`'s
  `untrusted`
  strips it, and these tests need it stripped.
  
  What the review found and did not file is the comment on mw-vzd5c00.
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
