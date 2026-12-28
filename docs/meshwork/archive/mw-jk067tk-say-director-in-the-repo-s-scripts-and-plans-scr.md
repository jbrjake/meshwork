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
status: done
created: 2026-12-03T16:27Z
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
- 2026-12-28T14:50Z open→doing — claimed by claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)
- 2026-12-28T15:04Z doing→done — verify exit 0 @ 8d87325+16

## comments
- 2026-12-05T18:49Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Five documents this task's body names as keeping the old word moved on 2026-12-05 and are now under docs/archive/: ASKS-analytics-and-field-study, FIELD-STUDY-session-transcripts, PLAN-proposals-implementation, PROPOSAL-analytics, PROPOSAL-spec-traceability. docs/reveal-prep.md had four sentences reworded the same day; its count of the old word is unchanged.
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Moved on 2026-12-05, second pass: docs/PLAN-demo-notes.md, docs/reveal-prep.md and docs/cost-baseline.md are now under docs/archive/, with the prioritization documents, the case study and bench-startup. This task's verify still names files that stay.
- 2026-12-05T19:20Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Correction to the note above: docs/reveal-prep.md is under docs/pending/, with the documents that wait on the director. docs/PLAN-demo-notes.md and docs/cost-baseline.md are under docs/archive/.
- 2026-12-24T23:24Z [claude (aa1e0250-e312-457a-9efd-51d1952f541a)] scripts/survey/ now says director: its scripts, README and BRIEF were revised for the 0.6 study on 2026-12-24 and the word went with them. One line of common.py still reads owner, on purpose, as an input spelling scrub-extra.txt may carry. The handoff's file list is amended to match.
- 2026-12-28T15:04Z [claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)] The scripts and plans say director. What changed, what stayed and why, and what was proven:
  
  Changed, by lines that carried the word: `scripts/cut-release.sh` 2, `scripts/mine_cost.py` 1, `scripts/mine_telemetry.py` 9, `scripts/mine_sessions.py` 7, `scripts/rubric/` 10 (`README.md` 6, `spans.py` 3, `prompts.py` 1), `docs/PLAN-meshwork-build.md` 5, `docs/release-notes/TEMPLATE.md` 1, `docs/pending/reveal-prep.md` 6 of 7, `docs/archive/PLAN-demo-notes.md` 2 of 3, `docs/archive/cost-baseline.md` 1. CLAUDE.md's rule on the word now names the scripts.
  
  Keys moved with the word. `mine_sessions.py` writes `director_min` on a stop's detail; `mine_telemetry.py` reads it and writes `director_h`, `director_min_median` and `director_ge30`. Nothing else reads the four: the survey scripts import regexes and helpers from `mine_sessions.py` and no wait. A scores file made by the earlier script carries `owner_min`, and the telemetry reads it as no minutes: make the pair again together, 33 s on the archive.
  
  Proven. The three miners ran on the transcript archive (`CLAUDE_PROJECTS`) before and after the edit: the three printed reports are the same bytes apart from the word, and `scores.json`, `events.jsonl` and the telemetry's `--json` apart from the four keys. `mine_cost.py --check` ok. `rubric/test_spans.py` ok, `--mutate` 5 of 5. `bash -n scripts/cut-release.sh`. Smoke ok.
  
  Left as written, each by its sense:
  - `docs/pending/reveal-prep.md` line 54 quotes the posture of record in `portfolio#po-g55b2d1`, word for word.
  - `docs/archive/PLAN-demo-notes.md` line 52, "the repo owner's identity", is whose git identity a commit carries.
  - `scripts/survey/common.py` reads `owner` as a spelling a `scrub-extra.txt` may hold.
  
  Departed from the handoff:
  - The two archived files are edited, where the handoff set them aside as finished. The title and the body name them, `mine_cost.py --write` regenerates `cost-baseline.md` and now prints the word, and CLAUDE.md cites `PLAN-demo-notes.md` for the full demo. Only the word moved in either.
  - No pattern in `mine_*.py` reads the held question, so there was none to widen. `scripts/survey/` reads `--director` and "questions to put to the director" alone, and for the 0.6 line it studies that loses nothing: no release printed the other word (the trees of v0.5.3 and earlier have neither line), source builds printed it from 2026-11-18 to 2026-12-03, v0.6.0 was tagged on 2026-12-07, and `common.era` counts this repo's sessions from the line's first tag. A survey pointed at the 0.5 line would count those source builds and miss `block --owner` in them.
  
  Store:
  - mw-60rm0vb is retitled.
  - mw-cvw8's handoff of 2026-12-02 is cleared, with a comment there: it described the days before v0.6.0 and nothing of the mirror.
  - Clearing it uncovered `ruling-without-quote` on mw-cvw8. Its comment of 2026-08-14 records the mirror's deferral and quotes nothing; the cleared handoff's quotes, on other subjects, had satisfied the check. The words cannot be quoted: no transcript of that day is on this machine or in the archive, whose earliest prompt for this repo is 2026-09-06. The finding stays until the director restates the deferral. Lint stands at 13 warnings, against 14 at 8d87325.
  - Not touched: the bodies and handoffs of other live tasks that say owner (mw-7cvse76, mw-ex5x0y2, mw-jzga8yj, and the body of mw-60rm0vb). They are records sessions wrote, lint reads both words, and a handoff reworded by this session would carry its name over a brief it did not check.
