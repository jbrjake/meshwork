---
id: mw-g1g1mcn
title: "Accept the flag spellings as batch keys — cat, doc, label — and name every bad key in one refusal"
category: core/authoring
seq: 390
verify: run cargo test batch_accepts_flag_spellings_and_reports_every_bad_key
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#61-close-the-naming-seams-text
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: done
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
- 2026-11-13T20:38Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T20:49Z doing→done — verify exit 0 @ 439ef40+1

## comments
- 2026-11-13T20:49Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 439ef40. The key pass of a batch document is src/cli/add_batch_keys.rs: a SPELLINGS table (cat, doc, label, from → category, docs, labels, discovered-from) rewrites the key before the parse, unknown keys are collected per entry, and split_documents calls refuse_unknown_keys once every document is read.
  
  Beyond the three Done bullets, found while in the code and fixed in the same commit:
  - A top-level line with no colon (`docs` or `status` alone) panicked on a slice at add_batch.rs:300. It is refused now: "`docs` is not a `key: value` line".
  - A key written twice in one task (`doc: a` / `doc: b` — the repeatable flag carried into the file, and the shape `show` prints) reached the parser and came back as "union-merge damage; run lint --fix", advice about files on disk. It is refused in the key pass with the list form. Accepting `doc:` made this path reachable, so it went with the task.
  
  Choices a later reader may want to revisit:
  - The nearest-key hint is edit distance, one edit for a short key and two from six letters up. A key with nothing that close (`tags`, `priority`) gets no hint; the refusal's last two lines list the keys a batch takes and the four spellings instead. No table of synonyms by meaning: the survey has 174 of 175 refusals on cat/doc/label and one other key, so there is no evidence to build one from.
  - Hard errors (a supplied id, a bad handle, a non-open status, two lines for one key) still stop at the first. Only unknown keys are collected.
  - The skill is unchanged: its body is at 8190 of 8192 bytes, and the point of the change is that the spelling stops mattering. `add --help` names the four spellings on the --batch line.
  
  Gate: ./verify_meshwork.sh exit 0, 384 tests.
