---
id: mw-njd7tm0
title: Refuse a code lint --explain does not know
parent: mw-2xxacs1
category: core/lint
seq: 330
verify: run cargo test e2e::lint_explain_refuses_an_unknown_code
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: open
created: 2026-12-06T16:49Z
---
Finding 21. `lint --explain nosuchcode` prints `no nosuchcode findings` and exits 0, so a misspelt code reads as a clean store.

## log
- 2026-12-06T16:49Z created
