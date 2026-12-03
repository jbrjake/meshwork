---
id: mw-74efpg5
title: "Move the session boundary into the binary, read from a source the store names — context_glob and context_regex in config.toml; close speaks and start refuses; the plugin's boundary hook goes"
status: dropped
category: plugin/hook
discovered-from: mw-gb21vc4
verify: "all(run cargo test e2e::boundary, absent hooks/session-boundary.sh, lacks src/boundary.rs CLAUDE, contains FORMAT.md context_glob)"
docs:
  - FORMAT.md#configtoml
  - docs/DESIGN-meshwork.md#§-6-cli-surface
seq: 170
created: 2026-12-03T14:41Z
---

The owner, 2026-12-03, in session. First, of the hook asking the shim for the store's line:
"if the hook runs on every close and start and then calls the binary, we're calling the binary
to call the binary. can the binary see the context window size itself so we don't need the hook
at all, and the binary just sends the warning?" Then, of reading the harness's transcript from
the binary: "nothing can be dependent on claude code … it at least has to be generic and
configurable, where the config.toml lets you specify a glob path to search and then a regex or
something for how to find the window size in that file."

What a search of the harness's raw documentation found (2026-12-03): a command run from the
session's shell is handed no context size. The status line command is (`context_window.*` on
stdin), two hook events that do not fire at a close or a start are, and an SDK host can ask.
So the size is read from a file, and which file is the store's to say.

The shape:

- `config.toml`, under `[session]`: `context_glob`, a path pattern (`~/` and `${NAME}` from
  the environment expand), and `context_regex`, applied to each line of the newest file the
  pattern matches. The last line that matches gives the size: the sum of its capture groups.
  Both or neither; a regex that does not compile or captures nothing stops the store loading.
- `close <id>`, once the task is closed and the context is past the store's line, prints the
  handoff sentence and the landing checklist. `start <id>` past the line refuses once per
  session and task, and the same start run again goes through.
- A store that names no source has no boundary. A pattern that names an environment variable
  this process does not have is not a session the source describes, and nothing is said. A
  source that should be readable and is not (no file, no matching line) is said at close.
- The binary names no harness: no environment variable, no path, no record shape of one.
- The plugin's `hooks/session-boundary.sh`, its two manifest entries, their tests and the
  `session` object `ready --json` gained in 46ea067 go.

Lands with FORMAT.md, DESIGN §6 (start and close), CLAUDE.md, and the skill's reference, which
gives an adopter the values for the harness the plugin serves.

## log
- 2026-12-03T14:41Z created
- 2026-12-03T14:41Z open→doing — claimed by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T14:44Z doing→dropped — The owner, 2026-12-03, in session: "i've decided i'm not good with this. drop the feature entirely." The session boundary is removed instead of moved.
