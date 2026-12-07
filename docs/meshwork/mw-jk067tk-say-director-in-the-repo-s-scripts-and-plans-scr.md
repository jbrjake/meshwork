---
id: mw-jk067tk
title: "Say director in the repo's scripts and plans — scripts/, PLAN-meshwork-build, PLAN-demo-notes, reveal-prep and the release-notes template"
parent: mw-56veaf6
needs: [mw-zstv9e0]
category: meta/claude-md
seq: 120
verify: "all(lacks scripts/cut-release.sh /[Oo]wner/, lacks docs/PLAN-meshwork-build.md /[Oo]wner/, lacks docs/release-notes/TEMPLATE.md /[Oo]wner/)"
docs:
  - CLAUDE.md#the-rest-of-the-tree
status: open
created: 2026-12-03T16:27Z
handoff: | # 2026-12-07T20:36Z claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
  Where v0.6.0 stands after the pre-release pass of 2026-12-07:
  
  - `./scripts/preflight.sh` is the pass. Its last run, at cb360f3, passed
  30 checks and failed 2, both on files that are the director's: the tree
  is not clean, and the notes are not committed as they read.
  - main is on GitHub through cb360f3, and `warm-cache` built that commit
  green on all four targets. A commit after it needs the same again before
  a cut: push, `gh workflow run warm-cache --ref main` unless the push
  touched `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`,
  `rust-toolchain.toml` or `warm-cache.yml`, wait for green, re-run the
  preflight. Never dispatch while a push run is on its way: runs share a
  concurrency group and the later one cancels the earlier.
  - The push went over https with gh's sign-in, because the ssh agent held
  no key: `git -c url."https://github.com/".insteadOf="git@github.com:" -c
  credential.helper= -c credential.helper='!gh auth git-credential' push
  origin main`.
  - Uncommitted and the director's:
  `docs/release-notes/RELEASE-NOTES-v0.6.0.md` carries one changed line
  from this pass, the `asks` transcript's author now `claude (<session
  id>)`, for them to review and commit. The rubric and citation-pins files
  below are as they were.
  - meshwork-demo-notes-portfolio is at 79740b6 locally and 9452635 on
  GitHub. 79740b6 answers jbrubin-net#jb-66pdza5; the director was asked
  in session whether to push it.
  - The command for the cut is `scripts/cut-release.sh v0.6.0`.
  CLAUDE.md's hard boundaries say who runs it and when.
  
  Before this task, what a session on 2026-12-07 left: every finding
  of the v0.6.0 review is fixed and its umbrella closed, each on its own
  green gate and commit, and all of it is on GitHub. The review itself is
  closed out:
  it is `docs/archive/REVIEW-v0.6.0.md`, and nothing about it is open.
  
  What those fixes left that later work can lean on:
  - `store_lock::hold` / `release` / `write`: a writing verb holds an
  advisory lock on `config.toml` (taken in `cli::lock_for`), gives it up
  around a verify, and every task file is written by rename. A new verb
  that writes goes in `lock_for`'s list; a new write of a task file goes
  through `store_lock::write`. `config.toml` itself is written in place.
  - `lint_codes::CODES` lists every lint code; both constructors of a
  finding assert theirs is in it, so a new code needs its line there.
  - `write::yaml_flow_scalar` for an item of an inline list,
  `write::refuse_unparseable` before a verb writes a file it built.
  - `registry::canonicalise_refs` reads former repo names as present ones
  in the portfolio union only.
  
  In the tree, uncommitted, from sessions on 2026-12-02 and 2026-12-05,
  and left as found: docs/pending/SPIKE-prioritization-rubric.md (Appendix
  A), docs/pending/PROPOSAL-citation-pins.md, scripts/pins/,
  scripts/rubric/
  and the archived task file of the citation-pins design. Commit by
  explicit
  path so none of it rides along.
  
  This task's own handoff, as it was:
  
  The tool half of the rename is done (the closed sibling under this
  task's
  parent; `tree` shows it): the binary, its tests,
  the skill, FORMAT.md, DESIGN, REQUIREMENTS, TRACE and CLAUDE.md say
  director. This task is what that one did not reach.
  
  How the first half was done, and it works here too: a read-only script
  printed every occurrence with its context so each could be judged by
  sense, then `scripts/batch_edit.py` applied five ordered literal rules
  ("an owner" → "a director", "An owner", "OWNER", "Owner", "owner").
  Judge
  before substituting: the word has other senses that stay.
  
  Files, with counts of the word as of the tool commit:
  
  - `scripts/cut-release.sh` 2, `scripts/mine_telemetry.py` 9,
  `scripts/mine_sessions.py` 7, `scripts/mine_cost.py` 1,
  `scripts/survey/` 22 across five files.
  - `docs/PLAN-meshwork-build.md` 5, `docs/PLAN-demo-notes.md` 3,
  `docs/reveal-prep.md` 7, `docs/cost-baseline.md` 1,
  `docs/release-notes/TEMPLATE.md` 1.
  
  What needs judgment, not substitution:
  
  - The mining and survey scripts read transcripts and the binary's
  output.
  The archive holds what earlier builds printed (`--owner`,
  `owner_questions`, "questions to put to the owner"), so a pattern there
  matches both words, as `WORDS` in `src/lint_prose.rs` does for lint.
  - Live task text that `prime` prints still says owner: the title of
  mw-60rm0vb, and the `handoff:` on mw-cvw8. Retitle with `set --title`;
  the handoff is another session's and is stale by prime's own warning.
  
  Not this task's to edit, and worth raising in session:
  
  - `docs/release-notes/RELEASE-NOTES-v0.6.0.md`, the director's untracked
  draft, says director throughout: they asked for that edit in session,
  and
  the file stays uncommitted for them. On line 17 the word was a quotation
  of what agents write in margins ('waiting on …'), changed with the
  rest.
  - `scripts/rubric/` and `docs/SPIKE-prioritization-rubric.md` are the
  director's uncommitted work.
  - `src/lint.rs:506` prints "in-flight work needs an owner" for a `doing`
  task nobody claimed. Leave it: that is someone holding a task, not the
  person a session answers to. The director read it the same way in
  session ("claimant is talking about owning a task no?").
  
  The README is committed with its four renamed lines; the director said
  "good to commit the readme" in session.
relates: [mw-60rm0vb, mw-cvw8]
---
The working documents and scripts the tool task does not reach:
`scripts/cut-release.sh`, `scripts/mine_*.py`, `scripts/survey/`,
`docs/PLAN-meshwork-build.md`, `docs/PLAN-demo-notes.md`,
`docs/reveal-prep.md`, `docs/cost-baseline.md` and
`docs/release-notes/TEMPLATE.md`.

A script that reads the binary's output or a transcript reads both words:
the transcript archive holds what older releases printed.

Left as written, being dated records: the FIELD-STUDY, CASE-STUDY, SPIKE,
PROPOSAL and ASKS documents, `PLAN-proposals-implementation.md`, and the
notes for shipped releases.

## log
- 2026-12-03T16:27Z created
- 2026-12-03T16:42Z handoff by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-03T16:42Z handoff by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-03T16:58Z handoff by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-03T17:05Z handoff by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-03T17:05Z handoff by claude (8ca3d4bd-dd77-4370-be28-b6deced49127)
- 2026-12-07T16:57Z handoff by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T17:07Z handoff by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T17:08Z handoff by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T18:33Z handoff by claude (565f42df-a68d-40cf-902c-363149079e32)
- 2026-12-07T18:38Z handoff by claude (565f42df-a68d-40cf-902c-363149079e32)
- 2026-12-07T20:36Z handoff by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T20:36Z handoff by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)

## comments
- 2026-12-05T18:49Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Five documents this task's body names as keeping the old word moved on 2026-12-05 and are now under docs/archive/: ASKS-analytics-and-field-study, FIELD-STUDY-session-transcripts, PLAN-proposals-implementation, PROPOSAL-analytics, PROPOSAL-spec-traceability. docs/reveal-prep.md had four sentences reworded the same day; its count of the old word is unchanged.
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Moved on 2026-12-05, second pass: docs/PLAN-demo-notes.md, docs/reveal-prep.md and docs/cost-baseline.md are now under docs/archive/, with the prioritization documents, the case study and bench-startup. This task's verify still names files that stay.
- 2026-12-05T19:20Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Correction to the note above: docs/reveal-prep.md is under docs/pending/, with the documents that wait on the director. docs/PLAN-demo-notes.md and docs/cost-baseline.md are under docs/archive/.
