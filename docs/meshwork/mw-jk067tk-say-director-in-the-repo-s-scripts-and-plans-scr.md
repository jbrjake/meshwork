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
handoff: | # 2026-12-07T22:49Z claude (37a1a26a-21d4-47bb-9bed-d2c4473b2dcc)
  v0.6.0 is released. The director said so in session on 2026-12-07 ("ok,
  let's cut the 0.6.0 release"):
  
  - The tag is 23c74e6 and main on GitHub is the same commit. The commit
  that carries this handoff is local.
  - The release is published with the four binaries and the skill tarball,
  and its body is the notes file in the tag.
  - Run after it was published, on macOS arm64: the README's install text
  at the tag fetched v0.6.0 and it ran, `init` on it wrote a store and the
  canonical shim, and the plugin hook at the tag moved a store the
  published v0.5.3 made to v0.6.0 with the real `curl`. The Linux and
  Windows binaries built green in `release.yml` and were not run.
  - `scripts/preflight.sh` passed 33 checks of 33 at a435fd0, the commit
  before the stamps. With no notes file that lacks a tag it stops at its
  first section, so it has nothing to check until the next notes are
  drafted.
  
  Nothing is uncommitted. What earlier handoffs here called the director's
  uncommitted work was committed before the cut, as found, because they
  asked for it in session ("make sure you get random stray files committed
  first, when they should be"): `docs/pending/PROPOSAL-citation-pins.md`
  with
  `scripts/pins/` and the archived task that asked for it, Appendix A of
  `docs/pending/SPIKE-prioritization-rubric.md` with `scripts/rubric/`,
  and the one changed line of the v0.6.0 notes.
  
  meshwork-demo-notes-portfolio is on GitHub at 79740b6, pushed because
  the director asked in session ("push the demo repo"). After the push
  `scripts/demo-full.sh` played it through from GitHub twice: on the
  release the three demo repos pin, v0.5.2, and on this build with
  `MESHWORK_BIN`.
  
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
  
  Files, with the count of lines that carry the word:
  
  - `scripts/cut-release.sh` 2, `scripts/mine_telemetry.py` 9,
  `scripts/mine_sessions.py` 7, `scripts/mine_cost.py` 1,
  `scripts/survey/` 22 across five files.
  - `docs/PLAN-meshwork-build.md` 5, `docs/release-notes/TEMPLATE.md` 1.
  - `docs/pending/reveal-prep.md` 7. `docs/archive/PLAN-demo-notes.md` 3
  and `docs/archive/cost-baseline.md` 1 are in the archive, with the
  finished documents.
  - Tracked since 2026-12-07 and under `scripts/`, so inside this task's
  title: `scripts/rubric/` says the word on 10 lines of three files
  (`README.md` 6, `spans.py` 3, `prompts.py` 1). Most of them attribute a
  quotation of the director. `scripts/pins/` does not say it.
  
  What needs judgment, not substitution:
  
  - The mining and survey scripts read transcripts and the binary's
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

## comments
- 2026-12-05T18:49Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Five documents this task's body names as keeping the old word moved on 2026-12-05 and are now under docs/archive/: ASKS-analytics-and-field-study, FIELD-STUDY-session-transcripts, PLAN-proposals-implementation, PROPOSAL-analytics, PROPOSAL-spec-traceability. docs/reveal-prep.md had four sentences reworded the same day; its count of the old word is unchanged.
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Moved on 2026-12-05, second pass: docs/PLAN-demo-notes.md, docs/reveal-prep.md and docs/cost-baseline.md are now under docs/archive/, with the prioritization documents, the case study and bench-startup. This task's verify still names files that stay.
- 2026-12-05T19:20Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Correction to the note above: docs/reveal-prep.md is under docs/pending/, with the documents that wait on the director. docs/PLAN-demo-notes.md and docs/cost-baseline.md are under docs/archive/.
