---
id: mw-g1g1mcn
title: "Accept the flag spellings as batch keys — cat, doc, label — and name every bad key in one refusal"
category: core/authoring
seq: 390
verify: run cargo test batch_accepts_flag_spellings_and_reports_every_bad_key
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#61-close-the-naming-seams-text
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`add --batch` is the main authoring path on 0.5.x (1,140 of 2,224 adds) and refuses the whole
document on the first key it does not know. Agents carry the flag's name into the file: 175
refusals in 137 of 585 sessions, `cat:` alone 159 of them, and the count is not being learned away
(24 in September, 101 in October, 50 in November). Each bad key costs a round trip.

Done:

- `cat:`, `doc:` and `label:` are read as `category:`, `docs:` and `labels:`. The file written
  carries the schema key, so nothing on disk changes and FORMAT.md is untouched. A task carrying
  both spellings of one key is refused.
- A key that is still unknown refuses the batch as now, and the refusal lists every bad key in the
  document in one pass — each with its task's position or handle, and the schema key nearest it.
- `add --batch --dry-run` prints the schema keys.

The test pins both halves: a document using the three flag spellings writes the schema keys; a
document with two unknown keys in two tasks names both in one refusal and writes nothing.

## log
- 2026-11-13T20:19Z created
