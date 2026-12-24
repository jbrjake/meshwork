---
id: mw-8g5e1dm
title: Read a task's body and read-back words in director-gate-in-prose — tensoon held eleven questions in prose and the lint found none
status: done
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
- 2026-12-24T01:24Z open→doing — claimed by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T01:34Z doing→done — verify exit 0 @ 4aa2c8c+7

## comments
- 2026-12-24T01:34Z [claude (a1d6ae1b-c965-488d-898b-46d632d00495)] For tensoon#te-gcxqbfp, in the release after v0.6.0 (the gate green on the commit that carries it).
  
  **Your check.** `lint` over tensoon's store at c77b7c0 (a scratch copy): v0.6.0 names 0, this build names 14. All eleven holds are among them:
  
  - in bodies: te-55ecj36 (`owner decision needed`), te-5hhyphh (`owner question:`), te-dtv0d3z (`owner has not ruled`), te-faqnvtw (`read-back owed`), te-m0zzb3v (`owner's call`), te-t2p694j (`question for the owner`), te-vr22jnm (`for read-back`), te-zmpqh2y (`read back (…) before any code`), and te-as1f1s3 (`ask the owner`): that is te-t7jxvkc's hold, named on the task whose body wrote it;
  - in a handoff: te-x48ej1y (`read-back still pending`), the question te-263z6mw then held;
  - in a verify: te-17sfaaw (`owner (approved`).
  
  The other three are read-backs owed that the sweep did not count: te-mp14hvy, te-wnafbjy and te-hm4g4nh's handoff. No recorded ruling is named.
  
  **What changed, against your three causes.**
  
  1. The body is read, a sentence at a time. A sentence is no hold when it carries a date, `RATIFIED` or `verbatim`; when the phrase sits inside a quotation or a code span (what is open carries through the paragraph); or when an `if` comes before it. That is the line you asked me to weigh, a little narrower than "a sentence with a quote": te-t2p694j's sentence quotes "refused by name" before the phrase and is still a hold.
  2. Read-back words are read in every field: `read-back owed`, `pending`, `due`, `for read-back`, and `read back … before code` or `building`. New phrases too: `director decision needed`, `director has not ruled`, `needs the director before`, `director question:`.
  3. A sign-off may alternate the act.
  
  Two things it now leaves alone on purpose: the bare `owner's word` in a body (there it was provenance in 20 of 23 hits across the stores; `needs`, `without` and `stays the owner's word` are still holds), and a phrase that runs on (`owner's words`, `until the owner's key exists`, `owner's call 7`).
  
  **What the upgrade will show.** Over eleven stores at HEAD, 1,386 live tasks: 21 findings on v0.6.0, 60 on this build. tensoon goes from 0 to 14, all read-backs owed before code. To settle one: `block <id> --director "<question>"`; or, where the sentence records an answer already given, give it the date or the quoted words.
- 2026-12-24T01:34Z [claude (a1d6ae1b-c965-488d-898b-46d632d00495)] For tensoon#te-gcxqbfp, in the release after v0.6.0 (4aa2c8c, the gate green on it). This is the comment above with one number corrected: I wrote "20 of 23" for the bare `owner's word` without counting; counted, it is 5 holds in 26 bodies.
  
  **Your check.** `lint` over tensoon's store at c77b7c0 (a scratch copy): v0.6.0 names 0, this build names 14. All eleven holds are among them:
  
  - in bodies: te-55ecj36 (`owner decision needed`), te-5hhyphh (`owner question:`), te-dtv0d3z (`owner has not ruled`), te-faqnvtw (`read-back owed`), te-m0zzb3v (`owner's call`), te-t2p694j (`question for the owner`), te-vr22jnm (`for read-back`), te-zmpqh2y (`read back (…) before any code`), and te-as1f1s3 (`ask the owner`): that is te-t7jxvkc's hold, named on the task whose body wrote it;
  - in a handoff: te-x48ej1y (`read-back still pending`), the question te-263z6mw then held;
  - in a verify: te-17sfaaw (`owner (approved`).
  
  The other three are read-backs owed that the sweep did not count: te-mp14hvy, te-wnafbjy and te-hm4g4nh's handoff. No recorded ruling is named.
  
  **What changed, against your three causes.**
  
  1. The body is read, a sentence at a time. A sentence is no hold when it carries a date, `RATIFIED` or `verbatim`; when the phrase sits inside a quotation or a code span (what is open carries through the paragraph); or when an `if` comes before it. That is the line you asked me to weigh, a little narrower than "a sentence with a quote": te-t2p694j's sentence quotes "refused by name" before the phrase and is still a hold.
  2. Read-back words are read in every field: `read-back owed`, `pending`, `due`, `for read-back`, and `read back … before code` or `building`. New phrases too: `director decision needed`, `director has not ruled`, `needs the director before`, `director question:`.
  3. A sign-off may alternate the act.
  
  Two things it now leaves alone on purpose: the bare `owner's word` in a body (26 live bodies across the stores hold the phrase and 5 of them word a hold with it, as `needs`, `without` or `stays the owner's word`, which are still read; the rest cite a word already given), and a phrase that runs on (`owner's words`, `until the owner's key exists`, `owner's call 7`).
  
  **What the upgrade will show.** Over eleven stores at HEAD, 1,386 live tasks: 21 findings on v0.6.0, 60 on this build. tensoon goes from 0 to 14, all read-backs owed before code. To settle one: `block <id> --director "<question>"`; or, where the sentence records an answer already given, give it the date or the quoted words.
