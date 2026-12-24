---
id: mw-et15q3w
title: Say in the skill whether a task whose whole work is the director's answer may close on the line reopen --answer writes
status: done
category: skill
discovered-from: mw-t09xk6m
relates: [tensoon#te-tvnfah8]
verify: contains .claude/skills/meshwork/references/verifies.md /director answered/
docs:
  - .claude/skills/meshwork/references/verifies.md#shapes
seq: 60
created: 2026-12-24T01:18Z
blocked-reason:
---

tensoon#te-tvnfah8, its second half, put to meshwork as "yours to answer". It is doctrine on
how the director's word closes a task, so it is the director's.

**The case.** tensoon's te-263z6mw put five decisions an agent had already built to the
director as a held question. Its whole work was the answer, so its verify waited on the line
`reopen --answer` writes: `contains <own file> /^- 20[0-9]{2}-…Z blocked→open — director
answered$/`. Red while held, green once answered.

**The texts that disagree.**

- `references/verifies.md`: a hold is "not a verify", and where the director's own act is
  the work "the verify may also wait on a line they write, date first so no CLI stamp can
  match it … the director writes the line; you never do."
- MW-M6: `reopen <id> --answer` "records the reply as a quoted comment by the session that
  heard it and releases the task". The CLI stamps that line, and `lint_prose.rs` reads it "as
  the record that the question was put and answered".

**The record.** The marker idiom (2026-08-12) is three months older than held questions
(2026-11-13). Lint reads the shape and passes both. Of 25 live verifies in eleven stores that
wait on a dated line in their own file, none waits on `director answered`.

**Options.**

1. Sanction it, and verifies.md names the pattern. Hole: a session that invents an
   `--answer` closes the task; the invented words sit quoted beside the line.
2. Refuse it: such a task closes with `close --waive "<the answer>"`. Hole: waiving becomes
   routine.
3. No such task: a question is held on the task its answer releases. Hole: a read-back of
   built work has only a closed task to hold it.

**Recommended:** 1. The line is the record MW-M6 defines; a hand-written line is for acts no
verb records (a publish, a push).

## log
- 2026-12-24T01:18Z created
- 2026-12-24T01:18Z open→blocked — a question for the director: A task whose whole work is your answer (tensoon held a read-back of five built decisions this way): may its verify wait on the line reopen --answer writes, '… blocked→open — director answered'? The skill today allows only a dated line you write yourself, 'so no CLI stamp can match it'. Recommended: yes, and the skill names the pattern; the other ways are close --waive with your answer, or no such task at all. The task body has the texts and the holes.
- 2026-12-24T15:19Z blocked→open — director answered
- 2026-12-24T15:20Z open→doing — claimed by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T15:27Z doing→done — verify exit 0 @ b8b34ea+5

## comments
- 2026-12-24T15:19Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] director, asked "A task whose whole work is your answer (tensoon held a read-back of five built decisions this way): may its verify wait on the line reopen --answer writes, '… blocked→open — director answered'? The skill today allows only a dated line you write yourself, 'so no CLI stamp can match it'. Recommended: yes, and the skill names the pattern; the other ways are close --waive with your answer, or no such task at all. The task body has the texts and the holes.": "yes."
