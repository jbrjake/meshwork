---
id: mw-v9em36j
title: Mine the sessions of meshwork-enabled projects for an adoption-by-version report and a case study of sessions on 0.6
category: meta/docs
verify: children done
docs:
  - scripts/survey/README.md
status: done
created: 2026-12-24T22:30Z
---
The one handle on the director's instruction of 2026-12-24: a thorough mining of
the sessions of every project that runs meshwork, over the whole transcript
archive, for two new documents. Other projects appear only as counts and as
generic descriptions of what happened to the tracker: no project, task, file or
domain is named.

## log
- 2026-12-24T22:30Z created
- 2026-12-24T23:24Z open→done — verify exit 0 @ 82dfd35+20

## comments
- 2026-12-24T23:24Z [claude (aa1e0250-e312-457a-9efd-51d1952f541a)] Both documents are written from one index of 2,314 sessions (the archive, the live transcripts and the older tarball, joined by scripts/survey/union.py): docs/archive/FIELD-STUDY-adoption-by-version.md, 1,862 adopter sessions against the release line each repo had pinned, and docs/pending/CASE-STUDY-sessions-on-0.6.md, 410 sessions on 0.6 with 177 read closely by seventeen analysts and 35 proposals, none filed. Every behaviour a finding rests on was run against a build of HEAD in a scratch store; aggregate.py leak is clean over both documents and the analysts' records. Two corrections made on the way and kept in the scripts: a session's era is the pin in force when it started (one adopter pinned 0.6.0 and went back to 0.5.3 ten minutes later), and the coordinating repo's own sessions count as an adopter's. The defect found while reproducing is mw-bajq8n8. Gate ran once over the whole change: all nine sections pass.
