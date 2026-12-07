---
id: mw-njd7tm0
title: Refuse a code lint --explain does not know
parent: mw-2xxacs1
category: core/lint
seq: 330
verify: run cargo test e2e::lint_explain_refuses_an_unknown_code
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: done
created: 2026-12-06T16:49Z
---
Finding 21. `lint --explain nosuchcode` prints `no nosuchcode findings` and exits 0, so a misspelt code reads as a clean store.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:26Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:32Z doing→done — verify exit 0 @ 85d1269+29
