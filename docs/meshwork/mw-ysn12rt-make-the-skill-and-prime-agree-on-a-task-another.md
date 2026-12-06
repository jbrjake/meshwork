---
id: mw-ysn12rt
title: Make the skill and prime agree on a task another session claimed
parent: mw-n4csnfp
category: skill
seq: 70
verify: contains .claude/skills/meshwork/SKILL.md /other sessions/
docs:
  - docs/DESIGN-meshwork.md#7b-prime-as-materialized-handoff-director-ruled-2026-08-06-four-rounds
status: blocked
created: 2026-12-06T14:04Z
blocked-reason: a question for the director
director-question: "prime says 'finish or release these first' over every doing task another session claimed, a claim made minutes ago by a session still running included; the skill says 'respect others' claims'. Which should a session do with a claim it does not hold — finish or release it whatever its age, or leave a fresh one alone (and how old is fresh)?"
attachments: [attachments/mw-ysn12rt/scan_doing.py, attachments/mw-ysn12rt/scan_doing.out.txt]
---
SKILL.md's loop says of `start`: "respect others' `[claimed: …]`". `prime`
prints, ahead of `next →`, every `doing` task that carries a claim this
session does not hold:

    started in other sessions, still doing (N) — finish or release these first (reopen <id> releases):

It says that over a claim made minutes ago by a session still running as
well as one left days ago. The age on the row is all that tells them apart.
The skill does not mention the block.

The closing comments of the task that built the block and of its umbrella
both left this "for the owner"; no answer is recorded.

Done, once the director says which holds: the skill's `start` bullet teaches
what to do with that block, in words that agree with what `prime` prints.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→blocked — a question for the director: prime says 'finish or release these first' over every doing task another session claimed, a claim made minutes ago by a session still running included; the skill says 'respect others' claims'. Which should a session do with a claim it does not hold — finish or release it whatever its age, or leave a fresh one alone (and how old is fresh)?

## comments
- 2026-12-06T14:25Z [claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)] What the record shows about a task in `doing` that another session claimed. The director asked for it on 2026-12-06, before answering the question this task holds: "i need more context here and a better overview of what you're actually seeing empirically."
  
  The two texts. SKILL.md, of `start`: "respect others' `[claimed: …]`". It dates from 2026-08-06, with the ruling that a claim is advisory: "a claim is a string: no locking, no enforcement, concurrency stays git's problem" (REQUIREMENTS §3). `prime`, ahead of `next →`: "started in other sessions, still doing (N) — finish or release these first (reopen <id> releases)". It is proposal 13 of the 0.5 case study and landed 2026-11-14.
  
  The block has never printed on a real claim. No release carries it. In this repo's 63 transcripts it printed seven times: test fixtures, the README replay's store, a scratch probe, and one gate run with no session author.
  
  The condition it reacts to is on record, because the 0.5 digest already lists `doing` tasks in its weather. `scan_doing.py` (attached, with its output) read 1,592 transcripts, every project on this machine. For each session that opened with a digest it took the `- doing <id>` rows, found the transcript that last ran `start <id>` before that moment, and read that transcript's own timestamps.
  
  - 1,165 sessions opened with a digest. 716 of them (61%) had a task in `doing`; 486 (42%) had one that another agent session started, two at the median and seven at most.
  - 1,050 such rows. The session that started the task was still writing in 5 of them (0.5%). It had ended under an hour before in 87, 1 to 24 hours before in 105, 1 to 7 days before in 252, over 7 days before in 601.
  - Sessions seldom overlap at all: at 18 of 1,165 starts (2%) another session of the same store was active within 30 minutes on both sides.
  - The session that started a task closed it later in 0 of the 1,050 rows.
  - What the new session did, by how long the claimant had been gone: under 1h, closed 41 of 87 and left 14 unnamed; 1 to 24h, closed 20 of 105 and left 42 unnamed; 1 to 7d, closed 9 of 252 and left 202 unnamed; over 7d, closed 3 of 601 and left 566 unnamed. Of the 5 whose claimant was still writing, one was closed by the new session and four were left alone.
  - `reopen` to release one: once in 1,050.
  - The 1,050 rows are 109 tasks. Nine of them stayed in `doing` past a week and make up 603 of the rows: each was printed at about 67 session starts and named at almost none.
  
  Read together: a claim seen at session start is a session that has ended in 995 rows of 1,000 and that never returns. A fresh one is a handoff, and the next session mostly finishes it. An old one is left where it is, by every session that sees it.
  
  Limits. 455 further rows have no `start` on record: run by hand, through an alias the scan does not read, or in a transcript not kept. A session on another machine is invisible. "Closed in the end" misses a close run through an alias. Rows repeat a task once per session start, which is what a session sees and not a count of tasks.
