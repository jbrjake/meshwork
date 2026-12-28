---
id: mw-cvw8
title: "mirror push create path: adopt-or-create (PLAN 3.1)"
status: open
category: plan/m3
needs: [mw-9zrd, mw-pvfrpd4]
verify: run cargo test e2e::mirror_create
seq: 900
docs:
  - docs/REQUIREMENTS-meshwork.md#§-h-github-push   # MW-H1, MW-H3
  - docs/DESIGN-meshwork.md#§-8-github-push
created: 2026-08-05
---

## log
- 2026-08-05 created
- 2026-12-02T22:40Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:41Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:41Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-03T03:19Z handoff by claude (89875b2a-a162-4afc-a61f-27df22b24db1)
- 2026-12-03T04:04Z handoff by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:05Z handoff by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:40Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T05:12Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T14:51Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T15:11Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T15:20Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)

## comments
- 2026-08-14T12:45Z [claude (session_016iEafFdzwyKAtsU3AEMhaU)] Owner ruling 2026-08-14: GitHub mirror work (all of M3, PLAN 3.1-3.5) deferred indefinitely — deprioritized to seq 900-940, relative order preserved. Not dropped: the requirements (MW-H*) stand, but no session should pick these up until the owner re-prioritizes. Skill/verify/M4 work proceeds ahead of them.
- 2026-12-28T14:59Z [claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)] Cleared the handoff written on 2026-12-02. It described where the pre-release work stood before v0.6.0, which shipped on 2026-12-07, and said nothing of the mirror: the release notes it calls an uncommitted draft are committed, and the repos it calls unpushed were pushed for the release. Its text is in git: git log -p -- docs/meshwork/mw-cvw8-mirror-push-create-path-adopt-or-create-plan-3-1.md
