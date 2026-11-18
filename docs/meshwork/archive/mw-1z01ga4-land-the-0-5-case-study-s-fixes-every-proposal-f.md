---
id: mw-1z01ga4
title: "Land the 0.5 case study's fixes — every proposal filed from it, and the harness-checklist skill line"
status: done
category: analysis
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#6-proposals
  - docs/CASE-STUDY-sessions-on-0.5.md#7-what-to-do-first
seq: 380
created: 2026-11-13T20:36Z
verify: children done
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
- 2026-11-18T17:13Z open→done — verify exit 0 @ 802453f+41

## comments
- 2026-11-13T22:11Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Session of 2026-11-13: twelve children closed, nine live.
  
  Closed, in order: mw-g1g1mcn (batch keys), mw-n33d0yx (q names), mw-xjmt3gg (q refusal lines), mw-rk17z29 (start names docs), mw-b4753q0 (close afterword), mw-63my2zm (step question, session tally), mw-4aqk818 (the answer under answered-by), mw-n0c0477 (asks by state, next:), mw-ecak0bt and mw-t9j81c4 (skill), mw-cakmb0f (typed forms), mw-nkkqybs (unwired mentions at start). Each carries a comment with what landed, what was chosen and what was measured.
  
  Put to the owner in the session's closing message, none of them settled here:
  1. The README's transcripts replay clean and now omit real output: `this session: …` after add and close, `needed it …` on two closes, the counts line and `next:` under `asks`. His to add or leave.
  2. The session tally counts from a per-clone ledger in `.cache/`. The alternative — `created by` and `closed by` in the task file, queryable for good — is in 9916525 and needs two README lines and a FORMAT.md sentence from him. See mw-63my2zm.
  3. The harness checklist needs `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` on models newer than Opus 4.7 / Sonnet 4.6 / Haiku 4.5. See mw-t9j81c4.
  4. mw-gehgg6f asks `drop` to print `reopen <id>` as the way back; `reopen` refuses a dropped task.
  5. Six remaining children add surface to a frozen CLI. The rulings their bodies quote were given in another session.
  
  mw-7zbm8x1 carries the handoff.
- 2026-11-13T22:12Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Notes on the live children after mw-7zbm8x1, in seq order, for the session that takes them:
  
  - mw-gehgg6f (drop): its Done says `drop` prints `reopen <id>` as the way back. `reopen` refuses a dropped task today — its allowed-from is blocked, doing, done, and tests/suite/e2e_lifecycle.rs asserts the refusal under the comment "dropped is terminal for reopen (DESIGN §6: blocked|doing|done)". Put to the owner before building: does `reopen` take dropped, or does drop name another way back? The `--reason` half does not depend on the answer.
  - mw-qyvszdz (prime lists other sessions' doing tasks; next → gets its last log line): output only. It spends prime's byte budget — 4,927 of 6,144 at the last gate, with two tasks doing.
  - mw-xpjt6dp, mw-t7j0yct, mw-qhrqfyy, mw-4tkwvdh, mw-fvgzd5b, mw-pepfjnw: each adds a flag, an argument, a view column, a grammar arm or a fourteenth view to a frozen surface. Their bodies quote the owner asking for the tasks, and two say he ruled the form (`block --owner` for mw-t7j0yct; `children done` only for mw-fvgzd5b). Those are claims from another session: confirm each with the owner in the transcript before DESIGN §6 or FORMAT.md moves.
- 2026-11-13T22:24Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] The owner answered the session's questions in the transcript of 2026-11-13. His words, and what each settles:
  
  - On the surface the six remaining children add (mw-xpjt6dp, mw-t7j0yct, mw-qhrqfyy, mw-4tkwvdh, mw-fvgzd5b, mw-pepfjnw), asked whether the rulings their bodies quote stand: "yes i ruled on those cli changes." A later session still confirms with him before DESIGN §6 moves; this is the record that he was asked and said yes.
  - On mw-gehgg6f: "yes let reopen take dropped, we've had incidents where tasks were improperly dropped and i had to ask the agent to restore them." Recorded on that task.
  - On the README: "please update the programmatic parts of the readme, like console output. please be sure you don't delete any inline comments i may have added that explained existing lines. do not add any editorializing." Done in the working tree and left uncommitted for him.
  - On the harness checklist: "whatever task tracking you are talking about is not what i am, because i absolutely see it on 5.x models, and sessions often find it when i explicitly ask them to give me visibility through task tracking … it does not need a custom CAPS flag." My note on mw-t9j81c4 said otherwise from one docs page and from a session that had no such tool. mw-t9j81c4 is reopened to take the flag out of the reference.
  - On `start` reading the mentions view: "we need a task to speed up start, 0.2s slower is not good." Filed as mw-5rkfft1, seq 505, a child here.
  
  That makes ten live children: mw-5rkfft1 and the nine named above and in the notes before this.
- 2026-11-13T23:19Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] Session of 2026-11-13, the second on this umbrella: three children closed, one filed and held, eight live.
  
  Closed, in order: mw-5rkfft1 (`start` reads its unwired mentions from the parsed store — 90 ms to 24 at 1K tasks, 69 to 13 on a copy of this store — with `perf::start_1k` and its baseline row), mw-7zbm8x1 (`dep add` onto an ask says what it held), mw-gehgg6f (`drop` prints the way back and wants `--reason` for a task in hand or an ask; `reopen` takes a dropped task). Each carries a comment with what landed, what was chosen and what was measured. Each closed on its verify and a green gate.
  
  Filed and blocked: mw-6xvnv53, the back-out of the harness-checklist teaching. The owner asked for it in this session on the ground that nothing configures the task-tracking tools for good. A settings file's `env` block does, and a probe on this machine showed the four Task tools offered with the line and absent without it. Put to him in the transcript when found; not answered by the end of the session. Nothing in the skill was removed.
  
  Live after this, in seq order: mw-qyvszdz (prime: other sessions' doing tasks, and next →'s last log line — it carries the handoff), then mw-xpjt6dp, mw-t7j0yct, mw-qhrqfyy, mw-4tkwvdh, mw-fvgzd5b, mw-pepfjnw.
  
  For the session that takes those last six:
  
  - The owner's "yes i ruled on those cli changes" is in the raw transcript of the session before this one, in a `user` record of 2026-11-13T22:18:51 — checked there, not taken from the comment above. In this session he said to continue with this umbrella and its children. Neither is a ruling on a spelling the task bodies leave open; where a body does not fix a flag's name or a refusal's wording, that choice goes to him.
  - SKILL.md's body is at 8,190 of 8,192 bytes, and each of the six adds a flag, an argument or a grammar arm that `arch::skill_names_every_verb_and_flag` wants taught in the same commit. Room comes from moving prose to `references/`, or from mw-6xvnv53 if the checklist bullet goes.
  
  For the owner, from this session's closing message:
  
  1. mw-6xvnv53: does the back-out stand, now that `"env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"}` in `~/.claude/settings.json` is known to turn the tools on in every session?
  2. The README's transcripts replay clean and omit one more real line: the second line `dep add` prints at README line 505, where its target is an ask. Beside the omissions listed in the comment of 22:11Z. His to add or leave.
  3. `start` has a budget in gate §7 that he did not set: under 100 ms at 1K tasks, the `ready` and `prime` number. It measures 23–25.
- 2026-11-13T23:47Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] The owner answered the first question of the comment above, in the transcript of 2026-11-13: "yeah keep the task stuff then, just don't note to users when it's off or on. if someone wants it on, they turn it on. if it's not in the tools, just don't try to use it."
  
  mw-6xvnv53, the back-out, is dropped with that as its reason. mw-2k1tzc7 did what he asked instead and is closed: the reference and the session-ritual bullet tell an agent whose session has no task tool to skip the checklist and say nothing — no note, no search, no word on turning it on.
  
  That makes sixteen children done, one dropped, seven live: mw-qyvszdz, which carries the handoff, then mw-xpjt6dp, mw-t7j0yct, mw-qhrqfyy, mw-4tkwvdh, mw-fvgzd5b, mw-pepfjnw. The checklist bullet stays, so the room those last six need in SKILL.md — 8,190 of 8,192 bytes — comes from moving prose to `references/`.
  
  Still his from that comment: the README line `dep add` now prints and its transcript omits, and the 100 ms budget `start` was given in gate §7.
- 2026-11-14T01:10Z [claude (397bc047-f9e0-4d83-8722-3f996c553dee)] Session of 2026-11-13, the third on this umbrella: two children closed, five live.
  
  Closed, in order, each on its verify and a green gate, each with a comment saying what landed, what was chosen and what was measured:
  
  - mw-qyvszdz — `prime` names the `doing` tasks other sessions claimed, directly ahead of `next →`, and `next →` carries its task's last log line (3984d7b).
  - mw-xpjt6dp — `ready` and `prime` take `--cat`, `--label`, `--under` and `--for`, and say what the scope leaves out (dfdbcc1). REQUIREMENTS has it as MW-M5.
  
  The owner's words in this session's transcript. He opened it with "continue work, documenting and committing as you go. focus on mw-1z01ga4 and its children." Asked what `--for <repo>` should keep, with three options, he chose "Answers + what it waits on (Recommended)"; the question told him the four flags would be recorded in DESIGN §6 and REQUIREMENTS §M as his ruling of that date, and they are.
  
  Live after this, in seq order: mw-t7j0yct, which carries the handoff, then mw-qhrqfyy, mw-4tkwvdh, mw-fvgzd5b, mw-pepfjnw. `ready --under mw-1z01ga4` lists them.
  
  For the session that takes them:
  
  - mw-t7j0yct opens on a question that is the owner's: how his answer to a `block --owner` question is recorded in his words, and how it releases the task. It was not put to him here — the task was not started.
  - SKILL.md's body is at 8,190 of 8,192 and each of the five owes it a clause. mw-xpjt6dp found its room in the grammar block's column padding, a repeated `[--json]` and a clause `references/verifies.md` already carried; that kind of room is spent.
  
  For the owner, from this session's closing message:
  
  1. The README's two `prime` transcripts omit one real line each: `  last log: …` under `next →`. Beside the omissions noted in the comments of 22:11Z and 23:19Z. His to add or leave.
  2. The block ahead of `next →` says "finish or release these first" over every claim another session holds, a claim made today by a session still running included. The skill says to respect others' claims; the age on the row is the only thing that tells the two apart.
  3. An ask that leads `next →` leads under a scope too. Putting it below a stated focus would be a change to MW-L4.
  4. Which prose leaves SKILL.md's body for `references/`, to make room for the five clauses still owed.
- 2026-11-18T16:03Z [claude (1aaed363-3a05-4df7-947d-daab14eeb455)] Session of 2026-11-18: three children closed, one live. The session before it on this date (844bd93a) closed mw-t7j0yct and re-cut the skill, and left its record in commits 345653a and 9f11f81 rather than a comment here.
  
  Closed, in order, each on its verify and a green gate, each with a comment saying what landed, what was chosen and what was checked:
  
  - mw-qhrqfyy — `lint <id>` and `lint --session` scope the rows and the repairs; the counts and the exit stay the store's (1dbaa6e). REQUIREMENTS has it as MW-M7.
  - mw-4tkwvdh — `attention.ready_since`, the age on `ready`'s rows, `ready-stale`, and `[decay] triage_days` (cfaa31e). MW-S17.
  - mw-fvgzd5b — `children done` in the verify grammar, and a refused close lists the live children (d90c834). MW-N5. This umbrella's own verify is that arm now.
  
  The owner's words in this session's transcript, in full: "continue work, documenting and committing as you go. focus on working through the last wave of tasks originating from analysis of session transcripts." He was asked nothing and ruled on nothing. Every choice a task body left open was made by the session and is listed, numbered, in that task's comment as his to reverse.
  
  Live after this: mw-pepfjnw, the upstream-closures view. It carries the handoff, and it opens on a question that is his — where the bookmark lives and what moves it. It was not started, so the question was not put.
  
  For the session that takes it: each of the three tasks was held to deliberate breaks before its gate — ten, fifteen and nine mutations, one at a time, each turning a test red. Two assertions that looked sound were not until a break showed it: `seq-collision` puts whichever id sorts first in the subject, so an assertion about "the session's row" was a coin flip on random ids, and a count of `ready-stale` rows had missed a task of the fixture that was itself ready.
  
  The gate failed once, on the third task: section 7 read every perf median doubled while another session compiled in a sibling repo, load average 32. The same tree passed whole once the load fell under 8. mw-fvgzd5b's comment has the numbers.
  
  For the owner, from this session's closing message:
  
  1. mw-pepfjnw's bookmark: a key in config.toml moved by a flag on an existing verb, or a line in the per-clone cache moved by the read itself. The first is shared and is new surface; the second is per clone and asks for none.
  2. The choices listed in the three tasks' comments — nine on mw-qhrqfyy, seven on mw-4tkwvdh, five on mw-fvgzd5b. The ones most worth his eye: `lint <id>` without `--fix` reads and writes nothing; "ready since" takes four moments where the body named two; `ready-stale` folds to one line in the text report, and names seven of this store's twelve ready tasks, parked work among them.
  3. The README says nothing of a lint scope, of the age on `ready`'s rows, or of `children done`. Its transcripts replay clean.
- 2026-11-18T17:13Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] Session of 2026-11-18, the third on this date: the last child closed, none live. The owner answered mw-pepfjnw's held question in the transcript, picking from the two shapes put to him: "(b) .cache/ line, moved by the read". The view, the weather line and the bookmark landed on that; mw-pepfjnw's comments carry what was built and what proved it.
  
  Choices made in mw-pepfjnw that are worth his eye:
  1. The weather line counts only the repos this store's live work waits on (a live cross-repo `needs`, a live ask's addressee). The view lists every registered repo's unlinked closures and flags those. Counting them all came to 65–97 a day in each of the 14 repos.
  2. Every `prime` that has a registry moves the bookmark: a re-run, a scoped run and `--json` are looks like any other, so a closure is reported once.
  3. The view has a text column, `closed`, beside `closed_at`, because the engine refuses a minute stamp as a timestamp literal and the line prints a minute stamp.
  4. README.md:451 says the derived layer is "thirteen views". It is fourteen. The word is his, nothing is drafted, and mw-peffrxe holds the question for him.
