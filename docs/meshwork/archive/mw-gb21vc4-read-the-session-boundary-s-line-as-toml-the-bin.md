---
id: mw-gb21vc4
title: "Read the session boundary's line as TOML — the binary parses [session] handoff_above_tokens and refuses what is no count, the hook asks the shim, and a line it cannot read is said"
status: done
category: plugin/hook
discovered-from: mw-n8kh51g
verify: "all(run cargo test e2e::plugin_hook_session_boundary_says_a_line_it_cannot_read, run cargo test e2e::session_line, lacks hooks/session-boundary.sh config.toml, contains FORMAT.md handoff_above_tokens)"
docs:
  - FORMAT.md#configtoml
seq: 170
created: 2026-12-03T04:49Z
---

The owner, 2026-12-02, in session, on what 7b7d893 shipped: "COMPLETELY UNACCEPTABLE … it's in
toml but it won't work if people actually try to use any toml features because i'm just hacking
it with sed and intentionally failed to [add] guards that would have called out my failure".

7b7d893 has the hook read `[session] handoff_above_tokens` out of config.toml with a sed range.
A dotted key, an inline table, a quoted number or a misspelled key is ignored, the line stays
750,000, and nothing says so.

What replaces it:

- The binary is the one reader of the key, with its TOML parser, so every spelling TOML allows
  is the same setting.
- A value that is not a whole number of tokens, 1 or more, is refused when the store loads, on
  every verb, with a message that names the key and the value.
- A key under `[session]` the binary does not know is a lint warning that names the key it does
  read: a misspelling is said, and FORMAT's rule that an unknown key never fails a reader holds.
- `prime --json` carries the store's line (`data.session.handoff_above_tokens`, null when the
  store names none). The hook asks the project's shim for it and never opens the config.
- A store whose shim gives no line (no shim, a binary older than the plugin, a config it
  refuses) is said by the hook, at a close under the plugin's line too. It never falls back
  without a word.
- A project with no store has nothing to ask and gets 750,000.

Lands with FORMAT.md's row, CLAUDE.md's paragraph, the hook's comments, DESIGN where it lists
what prime's JSON and lint carry, and the skill's lint reference if it lists codes.

## log
- 2026-12-03T04:49Z created
- 2026-12-03T04:49Z open→doing — claimed by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T05:11Z doing→done — verify exit 0 @ 46ea067+12

## comments
- 2026-12-03T05:11Z [claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)] What the work found, beyond the body. (1) `prime` is not a read: its upstream look moves the bookmark in .cache/upstream-seen (src/upstream.rs write_seen), so a hook that ran it would spend a session's look. The line rides `ready --json` instead, which the hook's checklist already ran; the hook now runs it once and uses the answer for both. (2) A warning would not have been seen: `lint --session` shows no config row and an old store carries hundreds of standing warnings, so a line in force nowhere is an error, and the queue's JSON flags it (`data.session.handoff_line_misplaced`) so the hook says it at a close too. (3) `show` reads a task file without loading the config, so a refused value stops the verbs that load the store (prime, ready, lint, q, start, close, add) and not that one. (4) Not caught by anything: a table and its key both misspelled (`[sesion] handoff_above_token`), since no reader may fail on a key it does not know and a guess at intent would be an error some store could not clear; and a plugin older than the key, whose hook draws 750,000 whatever the config says. (5) Not proven: Linux. The script ran under macOS /bin/sh, dash and bash with BSD tools; this machine has no GNU sed or grep and its Docker daemon was down. Eight deliberate breaks of the script each turned a named test red (the script that runs them is this session's scratchpad breaks.py: rows of name, old, new, test).
