# Lint codes that want a hand, and hand-edits

Read this when `lint` reports something `lint --fix` did not mend, or before
you edit a task file or `config.toml` by hand.

## One task, or this session's

`lint` reports the whole store, and in an old store that is hundreds of
standing warnings. A scope cuts the rows to what you asked about:

- `lint <id>` — one task.
- `lint --session` — the tasks this session wrote to: filed, closed, or
  changed with any verb that writes the task's file.

The rows are the findings on those tasks, and the findings elsewhere that
name one of them: a `seq-collision` or a `handoff-cites-closed` your write
caused sits on the other task. Nothing folds. The last line counts the
whole store, and so does the exit status:

```
warning[seq-collision] az-k7f3: seq 10 is shared with az-m2q8 — two live tasks cannot both come first; renumber one
1 finding(s) for the 2 task(s) this session touched — 0 error(s), 212 warning(s) in all
```

A scope with no rows is not a clean store. When the call fails on an error
the scope left out, it says so; bare `lint` lists it.

## What `--fix` mends

Mechanical damage: duplicate frontmatter keys left by a union merge, an id
minted twice in parallel clones, text stranded in the tail sections, a
missing `.gitattributes` line, a stale or missing shim (`shim-stale`,
`shim-missing`), a loose archive past the bundling threshold.

`--fix` follows the scope. `lint --fix <id>` writes that task's file and no
other, and names what it passed over:

```
fixed 1 file(s)
left unrepaired elsewhere — `lint --fix` mends them: az-p4d1, the archive (112 loose files)
```

Bare `lint --fix` mends all of it: every damaged task, the attributes file,
the shim, duplicate ids, the archive. Run it when the whole store's repair
is the change you mean to commit. Either way, read what it logged, commit.

## Codes that want your hand

`lint --explain <code>` prints one code's rows alone. Every finding says what
is wrong; these are the ones no `--fix` settles:

- `needs-behind` — a task is placed after work that needs it. Report it. The
  fix is a rank for one or a park for the other, and only the owner knows
  which.
- `ready-stale` — a task has been ready past the triage age while work
  filed after it was taken. Report it. Taking it, a new rank, a block with
  its reason or a drop settles it, and only the owner knows which. The text
  report folds these into one line; `lint --explain ready-stale` lists them.
- `spec-drift` — a pinned clause reads differently now. Re-read it, adjust
  the task if the work changed, then `cover <task> <ref> --repin`.
- `handoff-cites-closed` — a handoff names a closed task. Refresh the
  handoff, or drop it.
- `owner-gate-in-prose` — a block reason, a handoff or a verify waits on
  the owner, and the task holds no question for them. Put it to the owner
  if they are in the session; otherwise `block <id> --owner "<question>"`,
  so `prime` does.
- `verify-path-missing` — a verify reads a file that does not exist, so the
  task cannot close until it does. If the file moved, re-point the verify.
- `verify-shell` — a verify is legacy shell, behind the per-clone approval
  gate. Rewrite it as a predicate when one fits: `references/verifies.md`.
- `config-unknown-key` — an error: `config.toml` holds a handoff line where
  nothing reads it. Either a key under `[session]` is not
  `handoff_above_tokens` (most likely that key misspelled), or that key sits
  under another table or under none. Move or correct it: until then the
  store's handoff line is not in force.

## Hand-edits

Prefer the verbs. When you do edit a task file:

- A block value with blank lines inside (`handoff: |`, a list key) is
  replaced whole, or through `set`.
- `## log` and `## comments` stay the tail of the file. Body text goes above
  them.
- Run `lint` afterwards.

`config.toml` is edited by hand; no verb writes its settings. The one a
session meets is the handoff line. Past it, the plugin's boundary hook tells
the session at `close` to write the handoff and stop, and refuses the next
`start` once. The line is 750,000 tokens of context unless the store names
its own:

```toml
[session]
handoff_above_tokens = 400000
```

Any way TOML has of writing the key is the same setting. A value that is not
a whole number of tokens, 1 or more, stops the store loading, and the
refusal names the key and the value it found. Run `lint` afterwards: a key
or a table misspelled is `config-unknown-key`.
