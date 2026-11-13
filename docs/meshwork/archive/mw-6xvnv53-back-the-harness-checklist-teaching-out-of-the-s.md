---
id: mw-6xvnv53
title: Back the harness-checklist teaching out of the skill — the session-ritual bullet and references/checklist.md
status: dropped
category: skill
parent: mw-1z01ga4
relates: [mw-t9j81c4]
verify: "all(absent .claude/skills/meshwork/references/checklist.md, lacks .claude/skills/meshwork/SKILL.md /TaskCreate|TodoWrite/)"
docs:
  - .claude/skills/meshwork/SKILL.md#session-ritual
seq: 500
created: 2026-11-13T22:45Z
blocked-reason:
---

The owner, in the transcript of 2026-11-13: "please back out the task-tracking stuff. you were
right last session: it seems to be deprecated. when i saw it, i must have been running an old
build. disappointing, but it is what it is. no reason to have it there if no one will ever see it.
without a way to permanently configure claude code to use it, rather than a per-session env flag,
it's not worth supporting."

What that is in the tree, both landed under mw-t9j81c4: the session-ritual bullet in
`.claude/skills/meshwork/SKILL.md` that begins "The harness checklist is the owner's live view",
and `.claude/skills/meshwork/references/checklist.md`, whole. The four rules' sentence — "a
checklist, or a numbered list in a handoff, is not the ledger" — names no tool and stays.

Held before the first edit on the fact his reason rests on: a settings file's `env` block does
configure the tools for good. The first comment has the docs' words and the measurement. Put to
the owner in the same session: does the back-out stand?

Done, if it stands:

- the ritual bullet is gone and nothing in the skill names TaskCreate, TaskUpdate or TodoWrite;
- `references/checklist.md` is deleted;
- `scripts/smoke.sh` and the `arch::skill_*` tests are green.

If he keeps the teaching, the work is the other one — `references/checklist.md` says the tools are
off by default on newer models and names the settings line that turns them on — and this verify
is rewritten to see that.

## log
- 2026-11-13T22:45Z created
- 2026-11-13T22:45Z open→blocked — The owner's call, put to him in the transcript of 2026-11-13: his reason for the back-out was that nothing configures the task tools for good, and a settings env line does. Does the back-out stand?
- 2026-11-13T23:45Z blocked→dropped — The owner ruled in the transcript of 2026-11-13, shown that a settings line turns the tools on for good: "yeah keep the task stuff then, just don't note to users when it's off or on. if someone wants it on, they turn it on. if it's not in the tools, just don't try to use it." Nothing is backed out; what he asked for instead is mw-2k1tzc7.

## comments
- 2026-11-13T22:46Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] The evidence the hold rests on, gathered 2026-11-13 before any edit.
  
  The docs, each page fetched raw with curl and read, not summarized:
  
  - code.claude.com/docs/en/env-vars.md: "A variable you set in your shell lasts for that terminal session, while a variable in a settings file applies every time `claude` runs." And: "Add variables under the `env` key in a `settings.json` file, creating the file if it doesn't exist. Claude Code reads them directly from the file, so they take effect no matter how `claude` was launched." Its table gives `~/.claude/settings.json` as "You, in every project" and `.claude/settings.json` as "Everyone working in the project, checked into source control". The row for `CLAUDE_CODE_ENABLE_TODO_TOOLS`: "Set to `1` to get the task-tracking tools on every model … Requires Claude Code v2.1.233 or later". Other rows on that page say when a settings file's `env` block is ignored for them; this one does not.
  - code.claude.com/docs/en/tools-reference.md, "Task tool availability": the tools "are available by default only on Opus 4.7, Sonnet 4.6, Haiku 4.5, and earlier models … On every other model, Claude Code leaves the tools out unless you opt in … The default set described here applies in Claude Code v2.1.268 and later." Its own example of opting in through settings: `claude --settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'`.
  
  The measurement, on this machine, Claude Code 2.1.325, model claude-fable-5-2. Two headless sessions in an empty directory, `claude -p "Reply with the single word ok." --output-format stream-json --verbose --no-session-persistence`, reading the `tools` array of each `system`/`init` event:
  
  - nothing set: 25 tools, none of TaskCreate, TaskUpdate, TaskList, TaskGet, TodoWrite;
  - the same with `--settings '{"env":{"CLAUDE_CODE_ENABLE_TODO_TOOLS":"1"}}'`: 29 tools, TaskCreate, TaskGet, TaskList and TaskUpdate among them.
  
  Not measured: the checklist drawn in an interactive session with the line in a settings file — the probe saw the tools offered, not the display. No settings file on this machine carries the variable (`~/.claude/settings.json` and this repo's two have no `env` keys), and none was written.
  
  So the line that would give the owner the checklist in every session is `"env": {"CLAUDE_CODE_ENABLE_TODO_TOOLS": "1"}` in `~/.claude/settings.json`. Whether the shipped skill should teach a tool that an adopter's default session does not have is a separate question from whether he can have it, and both are his.
