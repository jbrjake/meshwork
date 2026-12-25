---
id: mw-vzd5c00
title: "Fix what the review of the changes since v0.6.0 found — two unapproved-execution paths, a runner clock, a why regression, a silent red-check, thin runner tests, two survey scripts"
category: core/verify
verify: children done
docs: [docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07, docs/DESIGN-meshwork.md#13-test-architecture--fixture-corpus-mw-j4j6]
status: open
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
