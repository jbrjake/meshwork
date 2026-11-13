---
id: mw-t9j81c4
title: "Teach the skill to keep the session's work visible on the harness checklist — the task in hand and its steps, ticked as they land"
category: skill
seq: 480
relates: [mw-ecak0bt]
verify: "all(contains .claude/skills/meshwork/SKILL.md /checklist/, exists .claude/skills/meshwork/references/checklist.md, lacks .claude/skills/meshwork/references/checklist.md CLAUDE_CODE_ENABLE_TODO_TOOLS)"
docs:
  - .claude/skills/meshwork/SKILL.md#session-ritual
  - docs/CASE-STUDY-sessions-on-0.5.md#2-what-got-better
status: done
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
- 2026-11-13T21:53Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:58Z doing→done — verify exit 0 @ aa26f27+3
- 2026-11-13T22:21Z done→open
- 2026-11-13T22:21Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:26Z doing→done — verify exit 0 @ db5d8d0+8

## comments
- 2026-11-13T21:58Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in aa26f27, with mw-ecak0bt.
  
  The session ritual has a bullet of its own where it had half a sentence: the harness checklist is the owner's live view; with its tools (`TaskCreate`/`TaskUpdate`, or `TodoWrite`), put the task you `start` on it with the steps you plan, before the work, and tick each as it lands; it is the display and the store is the record, so nothing lives only there. The ledger sentence of mw-ecak0bt sits in the rules above it: later-session work is a task, never a checklist row. Detail is in the new references/checklist.md.
  
  The tool names were checked against the raw page, code.claude.com/docs/en/tools-reference.md, fetched today, section "Task tool availability":
  
    "The task-tracking tools, `TaskCreate`, `TaskGet`, `TaskUpdate`, `TaskList`, and `TodoWrite`, are available by default only on Opus 4.7, Sonnet 4.6, Haiku 4.5, and earlier models. Wherever the tools are available, you get the four Task tools, or `TodoWrite` instead when you set `CLAUDE_CODE_ENABLE_TASKS=0`."
  
    "On every other model, Claude Code leaves the tools out unless you opt in. … Without the tools, Claude adds nothing to the task list while it works."
  
    "Export `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` before you start Claude Code … Claude Code then provides the same tools on every model and every provider"
  
  This bears on the number in this task's body. Use of the harness tool beside the store fell from 820 calls in 76 of 353 sessions to 209 in 23 of 585. On a newer model the tools are not in the session at all, so no skill sentence can produce a checklist there. The session that wrote this one had neither `TaskCreate` nor `TodoWrite` in its tool list. Whether the fall is agents ignoring the sentence or sessions without the tool, the survey did not separate; the second is at least part of it.
  
  So the sentence is conditional — "with its tools" — and the reference tells an agent that has neither to say so to the owner once, naming the environment variable, and carry on. Turning the tools on is the owner's: `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` in the environment Claude Code starts in. I did not set it anywhere; it is a settings change outside this repo's plugin.
  
  Not verified: whether naming a Task tool in a skill's `allowed-tools` opts a session in. The page names `--allowedTools` on the command line and says nothing about skill frontmatter, so the skill does not try it.
- 2026-11-13T22:24Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Reopened to correct the reference. My note above and references/checklist.md told an agent with no task-tracking tool to tell the owner about an environment variable. The owner, in the transcript of 2026-11-13:
  
    "whatever task tracking you are talking about is not what i am, because i absolutely see it on 5.x models, and sessions often find it when i explicitly ask them to give me visibility through task tracking. you must be looking at an outdated version? the thing where you see checkboxes at the bottom of the session that get marked off as work is completed so you can see what the agent is doing. it does not need a custom CAPS flag."
  
  What I can stand behind: the session that wrote the note had no such tool. Its tool list had none, and a search of its deferred tools for TaskCreate, TaskUpdate, TaskList, TaskGet and TodoWrite found none (Claude Code 2.1.325; no settings file names the tools or the variables). What I cannot stand behind: that this is what a 5.x session is like. The owner sees the checklist on 5.x models, and other sessions find the tools when asked. One docs page and one session were not grounds to write an instruction into the skill.
  
  The reference now says what the checklist is in the owner's terms — the checkboxes at the foot of the session — names both tool sets, and says the tools are not always in the list a session opens with: search the session's tools for them by name before deciding there are none. The variable is gone. The verify gained `lacks … CLAUDE_CODE_ENABLE_TODO_TOOLS` so it could see this work.
  
  Why this session had none while his do is not known.
