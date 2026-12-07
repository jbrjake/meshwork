---
id: mw-xhar6pz
title: Refuse children done over a child file that does not parse
parent: mw-sk392hz
category: core/verify
seq: 230
verify: run cargo test e2e::children_done_refuses_an_unreadable_child
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `src/verify_exec.rs:82-84` skips a child that is not `ParsedTask::Valid`, so an umbrella with one closed child and one live child whose frontmatter is broken verifies green. An unreadable child refuses by name, as a missing file does for `lacks`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T15:14Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:14Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:38Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:51Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:54Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T15:58Z doing→done — verify exit 0 @ 91a3f41+24
