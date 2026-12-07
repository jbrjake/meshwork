---
id: mw-srrnpvg
title: "Write a close onto the task file as it is after the verify, never the copy read before it"
parent: mw-hj3sx0k
category: core/lifecycle
seq: 50
verify: run cargo test e2e::close_keeps_writes_made_during_the_verify
docs:
  - docs/archive/REVIEW-v0.6.0.md#critical
status: done
created: 2026-12-06T16:49Z
---
Finding 4. `src/cli/close.rs:207` reads the file, the verify runs for up to 300 seconds, and `:247` (pass) and `:263-265` (the failed-attempt line) write text derived from that read. A comment and a `set --handoff` made by another session during the verify both exit 0 and are gone afterwards. The close re-reads the file once the verify returns and applies its edit to that.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T17:07Z open→doing — claimed by claude (811097e7-8dbc-4108-a2a5-fb2a51f718c5)
- 2026-12-06T17:14Z doing→done — verify exit 0 @ ce43fcc+23
