---
id: mw-ecak0bt
title: "Teach the eight case-study sentences in the skill — lessons and plans become tasks, owner questions are asked, asks are filed, wired softly and adopted one at a time, linked docs are read first"
category: skill
seq: 470
verify: "all(contains .claude/skills/meshwork/SKILL.md /lesson/, contains .claude/skills/meshwork/SKILL.md /ledger/, contains .claude/skills/meshwork/SKILL.md /asking/, contains .claude/skills/meshwork/SKILL.md /that\\s+turn/, contains .claude/skills/meshwork/SKILL.md /otherwise/, contains .claude/skills/meshwork/SKILL.md /one\\s+at\\s+a\\s+time/, contains .claude/skills/meshwork/SKILL.md /a\\s+lead/, contains .claude/skills/meshwork/SKILL.md /never\\s+lists/)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#66-sentences-for-the-skill-skill
  - docs/CASE-STUDY-sessions-on-0.5.md#38-where-the-lesson-goes
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
Eight sentences the binary cannot say for the owner. Of 152 tracker incidents the agent's
correction went to a memory file 47 times and to a task 28; an owner decision was parked in prose
18 times; an ask was unfiled, over-wired or consumed in bulk 26 times.

1. A lesson from the owner about the tracker becomes a task, an edge or a config line in the same
   turn. A memory file is not visible to the next session's `prime`.
2. Work planned for a later session is tasks with edges now. A harness todo list, or a numbered
   list in a handoff, is not the ledger.
3. A question for the owner is asked in the session that reaches it. Writing it into a handoff, a
   comment or a block reason is not asking.
4. An ask exists only as a task with `to:`. A gap found is filed that turn.
5. A new ask blocks only work that cannot run without its answer; otherwise `relates`.
6. Answered asks are adopted one at a time: read what the answerer wrote, close, adopt, commit.
7. Before work on a task: `show <id> --docs`. A linked document is a lead; the code is the fact.
8. A script that gates on blockers asks `why` or `q`; it never lists ids.

The SKILL.md body is 8,190 bytes against the 8,192-byte budget `scripts/smoke.sh` enforces, so
every sentence added displaces one. The budget does not move: room comes from moving
reference-grade prose into `references/`, which the body already points at.

The verify holds one phrase from each sentence; the wording around the phrase is free.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:53Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:58Z doing→done — verify exit 0 @ aa26f27+2

## comments
- 2026-11-13T21:58Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in aa26f27, one commit with mw-t9j81c4 so the skill prose is a single surface to reword.
  
  Where each sentence went, by the phrase the verify holds:
  1. lesson — Four rules, fourth: a lesson about the tracker becomes a task, an edge or a config line in the same turn; a memory file never reaches the next session's prime.
  2. ledger — same rule: work for a later session is tasks with edges now; a checklist, or a numbered list in a handoff, is not the ledger.
  3. asking — Four rules, third, ahead of the owner-scoped-fields sentence: a question for the owner is put to them in the session that reaches it.
  4. that turn — the asker's half: an ask exists only as a task with `to:`; a gap found is filed that turn.
  5. otherwise — the asker's half: it blocks only work that cannot run without its answer (`dep add … --needs`), otherwise `relates`.
  6. one at a time — the asker's half: answered asks are adopted one at a time, `asks`' `next:` first.
  7. a lead — a ritual bullet of its own: before work, `show <id> --docs`; `start` counts the links.
  8. never lists — the ritual's query bullet: a script that gates on blockers asks `why` or `q`.
  
  Sentences 6 and 7 now point at output that exists: `asks` prints `next:` and what the answerer wrote, and `start` prints the count of linked docs.
  
  The budget: body 8,190 → 8,166 of 8,192 bytes. Room came from
  - the lint paragraph: the list of codes that want a hand and the hand-edit rules moved to a new references/lint.md, one line each, worded from the binary's own findings;
  - the spec-clause paragraph: cut to the three verbs and a pointer; references/spec.md already had every sentence;
  - the description of what prime contains (the agent has it on screen), the gloss on `stats`, and the right-hand column of the rationalizations table;
  - one rationalization row removed, not moved: "The ask is out; I'll build around it meanwhile → dep add … --needs". It told the asker to block on every ask, which is the opposite of sentence 5.
  Nothing else was dropped. Every rule and every other rationalization row is still there.
  
  The arch guard earned its keep: my first wrap split `spec list` across two lines and `arch::skill_names_every_verb_and_flag` failed until the bullet was reflowed.
