---
id: mw-vzd5c00
title: "Fix what the review of the changes since v0.6.0 found — two unapproved-execution paths, a runner clock, a why regression, a silent red-check, thin runner tests, two survey scripts"
category: core/verify
verify: children done
docs: [docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07, docs/DESIGN-meshwork.md#13-test-architecture--fixture-corpus-mw-j4j6]
status: done
created: 2026-12-25T15:20Z
---
A review of the 83 commits since v0.6.0, at 7b3db06: the `src/` diff read whole,
and three independent reads of the runner route, the tests and the gate. Every
child was reproduced on a scratch store or mutation-tested before it was filed,
and each body carries what was observed.

Two children are unapproved execution from a merge that touches only
`docs/meshwork/`. The approvals half of the first is in v0.6.0 and the releases
before it; the rest is unreleased.

What was found and sits below the line of this tree is in the comment on this
task.

## log
- 2026-12-25T15:20Z created
- 2026-12-25T17:48Z open→done — verify exit 0 @ 9bf984c+4

## comments
- 2026-12-25T15:21Z [claude (0c1ea98b-2a0d-496b-81ee-7211077ae59c)] Found by the same review and not filed: below the line of this tree. At 7b3db06. "Re-run" means this session reproduced it; "reviewer" means one of the three independent reads did and this session did not repeat it.
  
  **The binary**
  - `lint` panics on a debug build from task text: `digits += count` (src/lint_verify.rs:291) overflows on `verify: grep -q ^1\d{18446744073709551615}- <its own file>`. A release build wraps and reports normally, so release assets are unaffected; this repo's own shim runs the debug build. Reviewer.
  - `import todo` writes a `verify:` whose regex does not compile: src/cli/import.rs:430 does not pass through `refuse_malformed`, as `add`, `add --batch` and `set --verify` do. `lint` then reports `verify-malformed`. Reviewer.
  - A two-commit branch (the test, then the task) landed by fast-forward is trusted: src/provenance.rs:87 holds the whole arrival only for commits that came through a merge commit. `start` ran the branch's test with no approval. Outside this diff: provenance.rs is unchanged since v0.6.0, and the release does the same. DESIGN §12b lists test-in-one-merge, task-in-a-later-one as an accepted residual; this is one branch. Re-run on HEAD.
  
  **Gate section 7**
  - A wall-clock budget is judged only while the reference reads within 1.1x of its row. A copy of the reference read over 1.1x in 24 of 30 windows at load 12 (1.05x to 1.33x), and one run gave both verdicts. `--strict` and `PERF_STRICT=1` still fail a section that was not judged. Reviewer.
  - With no count read (`retired` is `None` off macOS, or when `proc_pid_rusage` fails for all seven runs) the 1.5x wall is not held and the PASS line does not say so; the absolute budgets are then held strictly. Read.
  - `UPDATE_BASELINE=1` left exported holds each count to itself (tests/suite/perf.rs:153); the gate unsets only the proxy variables. Read.
  - A reseed keeps the lower `reference_us` (scripts/check-perf.sh:52), so a slower machine never judges wall-clock until the row is deleted by hand. Reviewer.
  
  **Scripts**
  - scripts/survey/features.py dies on a corpus with no session or no held question (`ZeroDivisionError`, `IndexError`), and counts any Bash command containing `meshwork` as a tracker command. Reviewer.
  - scripts/survey/versions.py:39 `ORDER` ends at `0.6`: a 0.7 session is dropped from every table. scripts/survey/common.py:121 sorts two pins of one minute as text, `v0.10` before `v0.9`. Reviewer.
  - scripts/program/__pycache__/common.cpython-312.pyc is tracked; `.gitignore` names only `scripts/__pycache__/`. Re-run.
  
  **Tests**
  - `lint::lint_director_gate_reads_the_body`: its word case is quiet for another reason than the one its doc names (the phrase is never read in a body). Reviewer.
  - The stub in tests/bin/runner cannot answer `describe` slowly or with noise on stderr, so a describe past its clock and the split of stdout from stderr are unreached. Reviewer.
  
  **Read and found sound**: the strand model against its SQL (the test executes DESIGN's statements on three unions); `on=` parsing and version comparison; argv construction and the child's environment; the route's verdict (a run that failed on one runner is never tried on another, a killed runner fails, `ok. 0 passed` is vacuous); `q --json` number widths; the batch filing of a held question; section 7's arithmetic, its seven tests and their rows.
- 2026-12-25T17:48Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] All eight children are closed, and a ninth filed and closed in the same session (mw-xvk2fn0: the fault of mw-j9x7sy5 in two more callers, and in v0.6.0). Each closed on its own verify and on a green `./verify_meshwork.sh`; eight gate runs in all, the first red on three library tests that kept a ledger outside a repository.
  
  What departed from the bodies as filed, each said in its task's comment:
  
  - mw-9z78yv8 asks the filesystem, not git by name: another spelling of the path (`RUNNERS.TOML`, a long s in `meshwork`) is the same file on APFS and a different path to git. And the refusal names `git rm`, not `git rm --cached`, which would leave the merged bytes on disk to be read as the clone's own.
  - mw-mpehggz returns when the spawned process exits, without waiting for the clock, and passes an interrupt on to the run's process group, which a group of its own would otherwise never get.
  - mw-9tt4wav found the published build reproducible to the byte, so what moved is exactly the fix: 6,217 closes became 4,984, and 0.6 costs 24% more requests per closed task than 0.5 where the study said 39%.
  
  Not verified anywhere in this tree, and for a reader to know before a release:
  
  - Two `cfg(not(unix))` arms are new and have not been compiled for Windows: `provenance::clone_own`'s (file identity through `same-file`) and `supervise`'s (the old thread code, moved). Both type-check in a scratch crate on macOS. The pre-release pass builds HEAD on every target and is where they are first built.
  - `provenance::in_store` compares directory entries where canonical paths would pass every test on this machine.
  
  Below the line of this tree, as the first comment here lists them, and untouched: the fast-forward provenance case, the gate section 7 notes, `features.py` and `versions.py` on an empty or a 0.7 corpus, the tracked `.pyc`, and the two test notes. One more from this session: `session-ledger` and the upstream bookmark in `.cache/` are read without mw-9z78yv8's check; neither is acted on by anything that spawns.
