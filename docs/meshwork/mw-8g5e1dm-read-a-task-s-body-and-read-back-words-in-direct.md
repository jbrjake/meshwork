---
id: mw-8g5e1dm
title: Read a task's body and read-back words in director-gate-in-prose — tensoon held eleven questions in prose and the lint found none
status: open
category: core/lint
answers: tensoon#te-gcxqbfp
verify: run cargo test lint::lint_director_gate_reads_the_body
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
seq: 10
created: 2026-12-24T01:24Z
---

tensoon#te-gcxqbfp: v0.6.0's `director-gate-in-prose` found none of the eleven questions
tensoon's store held in prose at c77b7c0. It reads the block reason, the handoff and the
verify; nine of the eleven were in bodies, one was read-back words in a handoff, and one was
a verify whose sign-off alternates the act (`owner (approved|ruled)`).

**What.**

- The body is read, a sentence at a time, since a body cites the director more often than it
  waits on them. A sentence is no hold when it carries a date, `RATIFIED` or `verbatim` (a
  record of when they spoke), when a quotation follows the phrase (their words, cited), or
  when an `if` precedes it (a condition that has not happened).
- A body is read for every phrase but the bare `director's word`, which there is provenance
  ("by the owner's word"); `needs`, `without` and `stays the director's word` are holds
  anywhere.
- New phrases, every field: `director decision needed`, `director has not ruled`, `needs
  the director before`, `director question:`.
- Read-back words, every field: `read-back owed`, `pending`, `due`; `for read-back`; and
  `read back … before code` or `building`, with `to the director` or a parenthesis between.
- A phrase ends at a word's end: `director's words` and `until the director's key exists`
  are not holds.
- A verify's sign-off may alternate the act: `director (approved|ruled)`.

**Measured** with a prototype of these rules, bodies only: at c77b7c0 all nine body holds
and no recorded ruling, plus two more read-backs owed (te-mp14hvy, te-wnafbjy). Over eleven
stores at HEAD, about 45 of 1,386 live tasks.

**Done when** `run cargo test lint::lint_director_gate_reads_the_body` passes, and `lint`
over tensoon's store at c77b7c0 names the eleven.

## log
- 2026-12-24T01:24Z created
