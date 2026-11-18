# Lint codes that want a hand, and hand-edits

Read this when `lint` reports something `lint --fix` did not mend, or before
you edit a task file by hand.

## What `--fix` mends

Mechanical damage: duplicate frontmatter keys left by a union merge, an id
minted twice in parallel clones, text stranded in the tail sections, a
missing `.gitattributes` line, a stale or missing shim (`shim-stale`,
`shim-missing`), a loose archive past the bundling threshold. Run
`lint --fix`, read what it logged, commit.

## Codes that want your hand

`lint --explain <code>` prints one code's rows alone. Every finding says what
is wrong; these are the ones no `--fix` settles:

- `needs-behind` — a task is placed after work that needs it. Report it. The
  fix is a rank for one or a park for the other, and only the owner knows
  which.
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

## Hand-edits

Prefer the verbs. When you do edit a task file:

- A block value with blank lines inside (`handoff: |`, a list key) is
  replaced whole, or through `set`.
- `## log` and `## comments` stay the tail of the file. Body text goes above
  them.
- Run `lint` afterwards.
