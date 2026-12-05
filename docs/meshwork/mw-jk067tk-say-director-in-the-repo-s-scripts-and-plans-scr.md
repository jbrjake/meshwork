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
handoff: |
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

## comments
- 2026-12-05T18:49Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Five documents this task's body names as keeping the old word moved on 2026-12-05 and are now under docs/archive/: ASKS-analytics-and-field-study, FIELD-STUDY-session-transcripts, PLAN-proposals-implementation, PROPOSAL-analytics, PROPOSAL-spec-traceability. docs/reveal-prep.md had four sentences reworded the same day; its count of the old word is unchanged.
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Moved on 2026-12-05, second pass: docs/PLAN-demo-notes.md, docs/reveal-prep.md and docs/cost-baseline.md are now under docs/archive/, with the prioritization documents, the case study and bench-startup. This task's verify still names files that stay.
- 2026-12-05T19:20Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Correction to the note above: docs/reveal-prep.md is under docs/pending/, with the documents that wait on the director. docs/PLAN-demo-notes.md and docs/cost-baseline.md are under docs/archive/.
