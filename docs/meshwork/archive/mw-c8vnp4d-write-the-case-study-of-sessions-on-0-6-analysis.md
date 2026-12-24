---
id: mw-c8vnp4d
title: "Write the case study of sessions on 0.6 — analysis, insight and proposals for what to change next"
parent: mw-v9em36j
category: meta/docs
verify: "all(exists docs/pending/CASE-STUDY-sessions-on-0.6.md, contains docs/pending/README.md CASE-STUDY-sessions-on-0.6.md)"
docs: [docs/archive/CASE-STUDY-sessions-on-0.5.md, scripts/survey/BRIEF.md]
status: done
created: 2026-12-24T22:30Z
---
The same job `docs/archive/CASE-STUDY-sessions-on-0.5.md` did for 0.5.x, for
sessions that started after their repo pinned 0.6.0: what the director still
types, where the tool helped, what the SQL shows is missing, and proposals.
Every tool behaviour a finding rests on is reproduced against the current
binary in a scratch store before it is written down, and
`scripts/survey/aggregate.py leak` runs over the draft. Its proposals wait on
the director, so the document lives in `docs/pending/` with a line in that
directory's README naming the decision it waits on.

## log
- 2026-12-24T22:30Z created
- 2026-12-24T22:37Z open→doing — claimed by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-24T23:24Z doing→done — verify exit 0 @ 82dfd35+19
