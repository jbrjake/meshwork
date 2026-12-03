---
id: mw-11x30q8
title: "Drop the session boundary's machinery and keep its rule — revert the hook, the checklist and the config line; prime's footer and the skill tell a session to mind its own context and wrap up at 75%"
status: done
category: plugin/hook
discovered-from: mw-74efpg5
verify: "all(absent hooks/session-boundary.sh, lacks .claude-plugin/plugin.json session-boundary, lacks FORMAT.md handoff_above_tokens, lacks src/store.rs handoff_above, contains .claude/skills/meshwork/SKILL.md /75%/, run cargo test e2e::prime_footer_rules)"
docs:
  - docs/REQUIREMENTS-meshwork.md
  - docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook
seq: 170
created: 2026-12-03T14:46Z
---

The owner, 2026-12-03, in session: "yeah no i've decided i'm not good with this. drop the
feature entirely."

The feature is the session boundary: past a line of context, the plugin told a session at
`close` to hand off and refused the next `start` once, with a landing checklist after the
sentence. What he was not good with is how it learns the context size. A command run in the
session's shell is handed none; the size was read from the harness's transcript, which he had
said is not to be relied on; and his rule is that nothing may depend on Claude Code. A source
named in config.toml by a glob and a regex was his own fallback, and he called it hacky before
dropping the feature.

It came in over four commits, none in a release (the newest tag is v0.5.3): d77cb27 (the hook
and its manifest entries), e07fc06 (the landing checklist), 7b7d893 and 46ea067 (the line in
config.toml: `[session] handoff_above_tokens`, the binary's parse and refusal, the lint error,
the `session` object in `ready --json`). All four are reverted. Nothing else those files gained
since is touched.

What goes: `hooks/session-boundary.sh`; the manifest's PostToolUse and PreToolUse entries; the
`[session]` table in FORMAT.md, `src/store.rs`, `src/lint.rs` and `src/cli/ready.rs`; the
tests; the paragraphs in CLAUDE.md and DESIGN; the skill's lines.

What stays is the rule, told to the agent instead of enforced on it. The owner, same session,
while the removal was under way: "keep in mind we DO still want this to be something we prompt
agents about at session start, have in the skill, etc … like agents need to be mindful on
their own of context limits … and start wrapping up when they hit 75%".

- `prime`'s footer gains a line of its own, so the two lines the README pastes keep their
  bytes: a session minds its own context, and at 75% of its window it wraps up: closes what is
  in hand, writes the handoff, starts nothing new.
- The skill's rules say the same, and so does this repo's session ritual in CLAUDE.md.
- MW-L6 and DESIGN §7b describe the footer as it now is.

Also staying: the case study's items 19 and 20, which are a study's proposals, with this task
as the ruling on them. The release notes draft is the owner's and still describes the hook.

## log
- 2026-12-03T14:46Z created
- 2026-12-03T14:46Z open→doing — claimed by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T14:51Z doing→done — verify exit 0 @ 054ae40+13

## comments
- 2026-12-03T14:51Z [claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)] Landed as 135d1cc (the revert) and 054ae40 (the rule); the gate ran over the two together and exited 0, all nine sections, 450 tests. The revert is `git revert` of d77cb27, e07fc06, 7b7d893 and 46ea067, none of them in a release tag; against the tree before the first of them, the files they touched differ only where 74e5219 and 0a4161d changed DESIGN. No tracked file outside the store and the case study names the boundary, the checklist or the config key. What the search of the harness's raw documentation found, for whoever is asked this again: a command run from a session's shell is handed no context size (47 environment variable names, none carries it; the inbox socket is inbound only; `claude agents --json` has no token field); the status line command is handed `context_window.*`, the SessionStart input on resume and the PreModelSwitch input carry `context_tokens`, and an SDK host has `getContextUsage()`. The README replay passes with the footer's third line because a transcript may omit a line; the README's two pastes of the footer now omit it, which is the owner's to paste in or leave. The release notes draft still describes the hook.
