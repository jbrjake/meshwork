---
id: mw-fzwx50e
title: Check a waive reason as block and drop check theirs
parent: mw-sk392hz
category: core/lifecycle
seq: 170
verify: run cargo test e2e::waive_reason_is_checked
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 14. `src/cli/close.rs:209-223` refuses only a `<…>` placeholder. A reason with a newline archives a file that no longer parses (`reopen` refuses it, `lint --fix` cannot mend it) and writes a date-first line into the log; an empty reason is taken and recorded as `waived: ""`. `block` and `drop` call `reject_controls`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:28Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T04:06Z open→doing — claimed by claude (d0dd50a2-6536-417c-8455-fc7c2746614a)
- 2026-12-07T04:09Z doing→done — verify exit 0 @ 9f5069e+24
