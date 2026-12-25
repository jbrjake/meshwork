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
handoff: | # 2026-12-25T17:49Z claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
  The tree that fixed what the review of the changes since v0.6.0 found is
  closed, umbrella and nine children (`prime` lists them under recently
  done). Each carries a comment on what was built and what departed from
  its body, and the umbrella's last comment lists what is not verified.
  Nothing of it is left to do. Three things a session should know before
  it touches the same ground:
  
  - A file under `docs/meshwork/.cache/` that git tracks is refused
  (`provenance::clone_own`, lint's `cache-tracked`). A test that
  hand-builds a store and runs `git add -A` needs the `.cache/.gitignore`
  that `init` writes, or it commits the approvals and they stop counting.
  - Every spawn of a verify goes through `src/supervise.rs`, in a process
  group of its own. A test that builds the binary's command without
  `meshwork()` must scrub `MESHWORK_RUNNER` itself.
  - Two `cfg(not(unix))` arms are new and have never been compiled for
  Windows (`provenance.rs`, `supervise.rs`). The pre-release pass's build
  of HEAD on every target is where they first are; if it fails there, that
  is why.
  
  Nothing in `docs/pending/CASE-STUDY-sessions-on-0.6.md` §8 beyond the
  three fixes of 2026-12-24 is ruled: file and build none of it. Its two
  figures for tracker commands per closed task, and the tables of
  `docs/archive/FIELD-STUDY-adoption-by-version.md`, were rebuilt on
  2026-12-25 with a close counted from `close` alone. main is ahead of
  upstream and not pushed.
  
  A push goes over https with gh's sign-in when the ssh agent holds no
  key: `git -c url."https://github.com/".insteadOf="git@github.com:" -c
  credential.helper= -c credential.helper='!gh auth git-credential' push
  origin main`. A push that touches no Cargo file starts no build:
  `gh workflow run warm-cache --ref main` builds main on every target, and
  it shares a concurrency group with a push run, so the later cancels the
  earlier.
  
  This task, which is what the tool half of the rename did not reach (the
  closed sibling under this task's parent; `tree` shows it): the binary,
  its tests, the skill, FORMAT.md, DESIGN, REQUIREMENTS, TRACE and
  CLAUDE.md say director.
  
  How the first half was done, and it works here too: a read-only script
  printed every occurrence with its context so each could be judged by
  sense, then `scripts/batch_edit.py` applied five ordered literal rules
  ("an owner" → "a director", "An owner", "OWNER", "Owner", "owner").
  Judge before substituting: the word has other senses that stay.
  
  Files, with the count of lines that carry the word, counted 2026-12-24:
  
  - `scripts/cut-release.sh` 2, `scripts/mine_telemetry.py` 9,
  `scripts/mine_sessions.py` 7, `scripts/mine_cost.py` 1.
  - `scripts/survey/` is done: its scripts, README and BRIEF say director.
  One line of `common.py` still reads the word, on purpose: a
  `scrub-extra.txt` written for the earlier study says `phrase = owner`,
  and both spellings are taken.
  - `docs/PLAN-meshwork-build.md` 5, `docs/release-notes/TEMPLATE.md` 1.
  - `docs/pending/reveal-prep.md` 7. `docs/archive/PLAN-demo-notes.md` and
  `docs/archive/cost-baseline.md` are in the archive, with the finished
  documents.
  - `scripts/rubric/` says the word on 10 lines of three files
  (`README.md` 6, `spans.py` 3, `prompts.py` 1). Most of them attribute a
  quotation of the director. `scripts/pins/`, `scripts/program/` and
  `scripts/perf-load/` do not say it.
  
  What needs judgment, not substitution:
  
  - The mining scripts read transcripts and the binary's
  output. The archive holds what earlier builds printed (`--owner`,
  `owner_questions`, "questions to put to the owner"), so a pattern there
  matches both words, as `WORDS` in `src/lint_prose.rs` does for lint.
  - Live task text that `prime` prints still says owner: the title of
  mw-60rm0vb, and the `handoff:` on mw-cvw8. Retitle with `set --title`;
  the handoff is another session's and is stale by prime's own warning.
  
  Left as written:
  
  - `docs/release-notes/RELEASE-NOTES-v0.6.0.md` is the notes for a
  shipped release.
  - `docs/pending/SPIKE-prioritization-rubric.md`, Appendix A included, is
  a dated study.
  - `src/lint.rs` prints "in-flight work needs an owner" for a `doing`
  task nobody claimed: that is someone holding a task, not the person a
  session answers to. The director read it the same way in session
  ("claimant is talking about owning a task no?").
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
- 2026-12-07T22:44Z handoff by claude (37a1a26a-21d4-47bb-9bed-d2c4473b2dcc)
- 2026-12-07T22:45Z handoff by claude (37a1a26a-21d4-47bb-9bed-d2c4473b2dcc)
- 2026-12-07T22:49Z handoff by claude (37a1a26a-21d4-47bb-9bed-d2c4473b2dcc)
- 2026-12-24T21:39Z handoff by claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
- 2026-12-24T21:39Z handoff by claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
- 2026-12-24T21:54Z handoff by claude (b60e2743-92ec-40cb-99d4-ca02871042b3)
- 2026-12-24T23:24Z handoff by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-24T23:25Z handoff by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-25T01:32Z handoff by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-25T02:12Z handoff by claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)
- 2026-12-25T02:12Z handoff by claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)
- 2026-12-25T17:49Z handoff by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:49Z handoff by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)

## comments
- 2026-12-05T18:49Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Five documents this task's body names as keeping the old word moved on 2026-12-05 and are now under docs/archive/: ASKS-analytics-and-field-study, FIELD-STUDY-session-transcripts, PLAN-proposals-implementation, PROPOSAL-analytics, PROPOSAL-spec-traceability. docs/reveal-prep.md had four sentences reworded the same day; its count of the old word is unchanged.
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Moved on 2026-12-05, second pass: docs/PLAN-demo-notes.md, docs/reveal-prep.md and docs/cost-baseline.md are now under docs/archive/, with the prioritization documents, the case study and bench-startup. This task's verify still names files that stay.
- 2026-12-05T19:20Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Correction to the note above: docs/reveal-prep.md is under docs/pending/, with the documents that wait on the director. docs/PLAN-demo-notes.md and docs/cost-baseline.md are under docs/archive/.
- 2026-12-24T23:24Z [claude (aa1e0250-e312-457a-9efd-51d1952f541a)] scripts/survey/ now says director: its scripts, README and BRIEF were revised for the 0.6 study on 2026-12-24 and the word went with them. One line of common.py still reads owner, on purpose, as an input spelling scrub-extra.txt may carry. The handoff's file list is amended to match.
