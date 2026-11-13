---
id: mw-1z01ga4
title: "Land the 0.5 case study's fixes — every proposal filed from it, and the harness-checklist skill line"
status: open
category: analysis
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#6-proposals
  - docs/CASE-STUDY-sessions-on-0.5.md#7-what-to-do-first
seq: 380
created: 2026-11-13T20:36Z
verify: docs/meshwork/meshwork q "SELECT live_children FROM graph WHERE id = 'mw-1z01ga4'" --json | grep -q '"rows":\[\[0\]\]'
---

The one handle on the work filed from the 0.5 case study. Its children are every proposal the
owner asked to have filed — items 1–13 (§6.1, §6.2), items 14 and 15, items 21–24 (§6.5) and the
§6.6 skill sentences — plus the harness-checklist skill line he added in the same request. `tree`
on this id lists them.

How to work it: the children are independent — no `needs:` edge joins them — and their `seq`,
390–590, is the order, the case study's §7 first. Take the lowest-`seq` open child, one at a time;
each closes on its own verify.

Not here: items 16–20 of the case study are unruled and unfiled.

This task closes when no child is live.

## log
- 2026-11-13T20:36Z created
