---
id: mw-n8kh51g
title: "Read the session boundary's line from the store's config — [session] handoff_above_tokens in config.toml, 750,000 when a project sets none"
status: done
category: plugin/hook
discovered-from: mw-7t3twtn
verify: "all(run cargo test e2e::plugin_hook_session_boundary_reads_the_stores_line, contains FORMAT.md handoff_above_tokens, contains CLAUDE.md handoff_above_tokens)"
docs:
  - FORMAT.md#configtoml
  - docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook
seq: 170
created: 2026-12-03T04:31Z
---

The owner, 2026-12-02, in session, on the release-notes sentence "The line is 750,000 tokens
for every project, so it only comes up on a 1M-context model": "this is just bad … fix it so
this can be customized in the .toml per project." This replaces the same day's earlier answer
of one number for every repo.

The session-boundary hook reads its line from the session's own store:
`[session] handoff_above_tokens` in `docs/meshwork/config.toml`, an integer of tokens. Absent,
or not a whole number of at least 1, the line is 750,000. A session whose project has no store
has no config to read and gets 750,000 too.

The hook is a shell script and reads the key itself, so a project gets its line at whatever
binary it pins and with no shim at all. It reads the one written form FORMAT.md gives: the
`[session]` table header on a line of its own and the key on a line under it, underscores
between digits and a trailing comment allowed.

The sentence the hook speaks keeps its shape; the number after "hands off above" is the
store's.

Lands with: the FORMAT.md config row, the CLAUDE.md paragraph (which says the line is one
number and lives in the script), and the by-hand harness check there, which lowers the line by
editing a copy of the script.

Not in this task: the release notes draft. The owner said he updates it himself.

## log
- 2026-12-03T04:31Z created
- 2026-12-03T04:32Z open→doing — claimed by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T04:39Z doing→done — verify exit 0 @ 7b7d893+12

## comments
- 2026-12-03T04:40Z [claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)] Landed as 7b7d893; the gate ran over that tree and exited 0, all nine sections. Proven: both new tests fail on a parser that takes the key from anywhere in the file and pass on the sed range; the script spawned under /bin/sh, /bin/dash and /bin/bash on macOS draws the same line in each; lint and ready print the same bytes for the alpha fixture with and without a [session] table. Not proven: Linux. This machine has no GNU sed and its Docker daemon was down, so the range has run on BSD sed only. The skill names neither the hook nor any config key, so FORMAT.md is the one place a reader finds the key. The release notes draft still says the line is one number for every project; the owner said in session he updates the draft himself.
