---
id: mw-t9j81c4
title: "Teach the skill to keep the session's work visible on the harness checklist — the task in hand and its steps, ticked as they land"
category: skill
seq: 480
relates: [mw-ecak0bt]
verify: contains .claude/skills/meshwork/SKILL.md /checklist/
docs:
  - .claude/skills/meshwork/SKILL.md#session-ritual
  - docs/CASE-STUDY-sessions-on-0.5.md#2-what-got-better
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
The owner asked for this on 2026-11-13: "skill prose additions to tell the agent to make its
activity visible to the user by using claude code harness task-tracking tools, so it shows that
nice little checklist to the user."

The skill's one sentence on it — "Mirror the task you start into the harness todo; the store stays
the record" — sits mid-paragraph in the session ritual, and use of the harness tool beside the
store fell from 820 calls in 76 of 353 sessions before 0.5.x to 209 in 23 of 585 on it. The
checklist is the owner's live view of a session: what is in hand, what comes next, what just
landed.

Done — the session ritual tells the agent to:

- put the task it `start`s on the harness checklist, with the steps it plans, before the work;
- tick each step as it lands, so the display tracks the work and not a summary written afterwards;
- name the harness task-tracking tools the way the session has them — check the current Claude
  Code tool names when writing; the skill loads under more than one.

It is written together with the ledger sentence of the case-study task: the checklist is the
display and the store is the record, so nothing lives only on the checklist, and work for a later
session is a task and never a checklist row.

The SKILL.md body is 8,190 bytes against the 8,192-byte budget `scripts/smoke.sh` enforces; the
prose displaces something or moves it to `references/`.

## log
- 2026-11-13T20:19Z created
