---
id: mw-gbkfvh2
title: Write task files by temp-and-rename so concurrent verbs lose nothing
parent: mw-sk392hz
category: core/store
seq: 250
verify: run cargo test e2e::concurrent_writes_all_land
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. Every write is read, modify, `fs::write` in place. Thirty parallel `comment` calls on one file landed 27; sixty on sixty tasks of one bundle landed 24 to 31, the rest exiting 0, and some readers saw a truncated bundle and reported `<id> not found`. A rename makes a reader see a whole file; whether two writers to one file need a lock as well is the open part.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:03Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:10Z doing→done — verify exit 0 @ 041fa98+36
