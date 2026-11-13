---
id: mw-6xvnv53
title: Back the harness-checklist teaching out of the skill — the session-ritual bullet and references/checklist.md
status: blocked
category: skill
parent: mw-1z01ga4
relates: [mw-t9j81c4]
verify: "all(absent .claude/skills/meshwork/references/checklist.md, lacks .claude/skills/meshwork/SKILL.md /TaskCreate|TodoWrite/)"
docs:
  - .claude/skills/meshwork/SKILL.md#session-ritual
seq: 500
created: 2026-11-13T22:45Z
blocked-reason: "The owner's call, put to him in the transcript of 2026-11-13: his reason for the back-out was that nothing configures the task tools for good, and a settings env line does. Does the back-out stand?"
---

The owner, in the transcript of 2026-11-13: "please back out the task-tracking stuff. you were
right last session: it seems to be deprecated. when i saw it, i must have been running an old
build. disappointing, but it is what it is. no reason to have it there if no one will ever see it.
without a way to permanently configure claude code to use it, rather than a per-session env flag,
it's not worth supporting."

What that is in the tree, both landed under mw-t9j81c4:

- the session-ritual bullet in `.claude/skills/meshwork/SKILL.md` that begins "The harness
  checklist is the owner's live view";
- `.claude/skills/meshwork/references/checklist.md`, whole.

The sentence in the skill's four rules — "a checklist, or a numbered list in a handoff, is not the
ledger" — is mw-ecak0bt's and says where later work does not live. It names no tool and stays.

Held before the first edit, on the fact his reason rests on. Something does configure it for good:
the `env` block of a settings file.

- code.claude.com/docs/en/env-vars.md, read raw on 2026-11-13: "A variable you set in your shell
  lasts for that terminal session, while a variable in a settings file applies every time `claude`
  runs." And: "Add variables under the `env` key in a `settings.json` file … Claude Code reads
  them directly from the file, so they take effect no matter how `claude` was launched." Its table
  gives `~/.claude/settings.json` as "You, in every project" and `.claude/settings.json` as
  "Everyone working in the project, checked into source control".
- code.claude.com/docs/en/tools-reference.md, "Task tool availability": the tools "are available
  by default only on Opus 4.7, Sonnet 4.6, Haiku 4.5, and earlier models … On every other model,
  Claude Code leaves the tools out unless you opt in", from v2.1.268. Its own example of opting in
  through settings is `claude --settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'`.
- Measured on this machine, Claude Code 2.1.325, model claude-fable-5-2, two headless sessions
  (`claude -p … --output-format stream-json --verbose`), reading the tool list of each `init`
  event: with nothing set, 25 tools and none of TaskCreate, TaskUpdate, TaskList, TaskGet,
  TodoWrite; with `--settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'`, 29 tools, the four
  Task tools among them.

Not measured: the checklist drawn in an interactive session with the line in a settings file. The
probe saw the tools offered, not the display. No settings file on this machine carries the
variable.

Put to the owner in the same session, with the above: does the back-out stand?

Done, if it stands:

- the ritual bullet is gone from SKILL.md and nothing in the skill names TaskCreate, TaskUpdate or
  TodoWrite;
- `references/checklist.md` is deleted;
- `scripts/smoke.sh` and the `arch::skill_*` tests are green.

If he keeps the teaching instead, this task's work is the other one — `references/checklist.md`
says the tools are off by default on newer models and names the settings line that turns them on
— and its verify is rewritten to see that.

## log
- 2026-11-13T22:45Z created
- 2026-11-13T22:45Z open→blocked — The owner's call, put to him in the transcript of 2026-11-13: his reason for the back-out was that nothing configures the task tools for good, and a settings env line does. Does the back-out stand?
