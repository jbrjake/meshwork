# Lint codes that want a hand, and hand-edits

Read this when `lint` reports something `lint --fix` did not mend, or before
you edit a task file by hand.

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

`lint --explain <code>` prints one code's rows alone, and refuses a code lint
does not have, naming the nearest. Every finding says what
is wrong; these are the ones no `--fix` settles:

- `needs-behind` — a task is placed after work that needs it. Report it. The
  fix is a rank for one or a park for the other, and only the director knows
  which.
- `ready-stale` — a task has been ready past the triage age while work
  filed after it was taken. Report it. Taking it, a new rank, a block with
  its reason or a drop settles it, and only the director knows which. The text
  report folds these into one line; `lint --explain ready-stale` lists them.
  The age is `[decay] triage_days` in `docs/meshwork/config.toml`, 14 when
  unset, and the director's to set.
- `spec-drift` — a pinned clause reads differently now. Re-read it, adjust
  the task if the work changed, then `cover <task> <ref> --repin`.
- `handoff-cites-closed` — a handoff names a closed task. Refresh the
  handoff, or drop it.
- `director-gate-in-prose` — a block reason, a handoff, a verify or the
  body waits on the director (a call that is theirs, a read-back owed before
  code), and the task holds no question for them. Put it to the director if
  they are in the session; otherwise `block <id> --director "<question>"`,
  so `prime` does. A sentence that records what they already said is not
  one: give it the date, or their words in quotes.
- `question-unheld` — a task carries `director-question:` and is not
  blocked, so the queue offers it and `prime` asks nothing: a hand edit or
  a merge leaves that. `block <id> --director "<question>"` holds the
  question. If the director already answered it, delete the line.
- `verify-path-missing` — a verify reads a file that does not exist, so the
  task cannot close until it does. If the file moved, re-point the verify.
- `verify-shell` — a verify is legacy shell, behind the per-clone approval
  gate. Rewrite it as a predicate when one fits: `references/verifies.md`.
- `verify-no-runner` — a `run` asks for a platform (`on=`) that no runner
  of this clone is, so the task cannot close here. Leave it for a clone
  that has the runner, or name one for this clone: `references/runners.md`.
  On `docs/meshwork/.cache/runners.toml` itself, the file does not read
  and no `run` goes anywhere until it is mended.
- `cache-tracked` — an error: git tracks this clone's approvals
  (`.cache/trusted-verifies`) or its runners (`.cache/runners.toml`), so
  the file came by a commit and is not read. It approves nothing, or
  routes no `run`. Run the `git rm` the finding names and commit: it
  deletes the file, which `git rm --cached` would leave on disk to be
  read as the clone's own. Then approve again at `close --approve`, or
  write the clone's runners again from `references/runners.md`.

## Hand-edits

Prefer the verbs. When you do edit a task file:

- A block value with blank lines inside (`handoff: |`, a list key) is
  replaced whole, or through `set`.
- `## log` and `## comments` stay the tail of the file. Body text goes above
  them.
- Run `lint` afterwards.
