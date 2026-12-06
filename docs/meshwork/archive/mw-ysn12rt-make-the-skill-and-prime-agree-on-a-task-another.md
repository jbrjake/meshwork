---
id: mw-ysn12rt
title: Make the skill and prime agree on a task another session claimed
parent: mw-n4csnfp
category: skill
seq: 70
verify: "all(run cargo test prime_splits_other_sessions_doing_at_a_day, contains .claude/skills/meshwork/SKILL.md /under 24h/, lacks .claude/skills/meshwork/SKILL.md /respect/)"
docs:
  - docs/DESIGN-meshwork.md#7b-prime-as-materialized-handoff-director-ruled-2026-08-06-four-rounds
status: done
created: 2026-12-06T14:04Z
blocked-reason:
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
- 2026-12-06T14:33Z blocked→open — director answered
- 2026-12-06T14:36Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:42Z doing→done — verify exit 0 @ 5049fc1+21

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
- 2026-12-06T14:33Z [claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)] director, asked "prime says 'finish or release these first' over every doing task another session claimed, a claim made minutes ago by a session still running included; the skill says 'respect others' claims'. Which should a session do with a claim it does not hold — finish or release it whatever its age, or leave a fresh one alone (and how old is fresh)?": "let's go with option B. i don't want to lose the option of parallel sessions. but they're not going to run over 24 hours. this may require a code change as well to make sure what the cli displays to agents aligns with what the skill will tell them about this now."
- 2026-12-06T14:42Z [claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)] What landed, what was chosen where the ruling left room, and what is the director's.
  
  Landed. `prime`'s block is two groups by the claim's age: under 24h, "a session may still be running these: leave them unless the director hands you one"; 24h or more, "finish or release these first (reopen <id> releases)", directly ahead of `next →`. SKILL.md says the same two things in its Start bullet, and its `start` line no longer says to respect others' claims. `src/cli/prime_doing.rs`; DESIGN §7b 2c; `e2e::prime_splits_other_sessions_doing_at_a_day` holds the line at 23h59 and at 24h.
  
  Chosen:
  
  - The age is measured to the minute, from the stamp on the task's last `→doing` log line. The block aged claims in whole calendar days before, and a claim 20 hours old read `1d`.
  - A row a session may still hold shows hours (`4h`); the rest show days, as before.
  - A date with no time is read as midnight UTC. `start` has minted minute stamps since August, so this touches only old or hand-written lines.
  - A claim with no dated transition goes with the left work: `start` always writes one, so no running session made it.
  - The order: the claims to leave first, then the work to take, so the line that says to act is the one directly above `next →`.
  - Each group is capped on its own: five rows, three under the byte budget.
  - `--json` rows gain `age_hours` and `may_be_running`; nothing was renamed.
  - The line is a constant, 24 hours, not a config key: the director gave it as a fact about how he runs sessions.
  
  Not built: `reopen`, `close` and `drop` on a task another session claimed under 24h ago say nothing about the claim. `prime` is the one place the rule is printed.
  
  What follows from the rule is a question, and it is held on the task filed from this one: a session that stops with a task still in `doing` leaves a claim the next session is now told to leave for a day.
