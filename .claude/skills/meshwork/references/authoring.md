# Filing tasks, wiring them, changing their fields

Read this before you file several tasks at once, put an edge between two,
or set a field other than `verify:` and `seq:`. One task with its verify,
docs, body, category and rank is in SKILL.md.

## One task

```
meshwork add "Fix the door check" --verify 'run cargo test door_check' \
  --docs docs/DESIGN.md#doors --body @notes.md --cat engine/doors --seq 120
```

`add` prints the id. Only the title is required, but a task with no
`verify:` draws a lint warning and `start` refuses it, and a `--docs` link
that leads nowhere is warned about as you file.

| Flag | Writes |
|---|---|
| `--body "text"`, `@file`, `-` | the description. Use `@file` or `-` for prose: it never passes through shell quoting. |
| `--verify '<predicate>'` | the close gate. The grammar is in SKILL.md; shapes in `verifies.md`. |
| `--docs <path>#<anchor>` | a linked document, repeatable. Anchors follow GitHub's slug rules; `repo#path#anchor` crosses repos. |
| `--cat a/b` | the category, a slash path. `prime` rolls up by its first two segments. |
| `--label <l>` | a cross-cutting label, repeatable. |
| `--seq <n>` | the rank: an integer, lower sooner, gaps of 10. |
| `--needs <id>` | a hard dependency, repeatable. `repo#id` crosses repos. |
| `--parent <id>` | the umbrella this task sits under. Same repo only. |
| `--from <id>` | provenance: the task this one was discovered from. |
| `--relates <id>` | a soft link, repeatable. |
| `--to <repo>`, `--answers <gid>` | an ask, and the answer to one: `asks.md`. |
| `--dry-run` | prints the file it would write, and writes nothing. |

`add --from <id>` asks whether the new task is a step of that one, when you
hold `<id>` in `doing` or when this session closed it. If it is, finish it
there, after `reopen <id>` when it was closed.

## How tasks mesh

- `--parent` makes an umbrella. A parent is hidden from `ready` while a
  child is live.
- `--needs` gates `ready`: the task is held until every target is done or
  dropped. `why <id>` names what holds it.
- `relates:` is soft. It gates nothing and says the two belong together.
- `--from` is provenance and gates nothing.
- Priority is the graph, then `seq`. There is no priority field and no due
  date.

## Several tasks at once

Several tasks from one source go in one `add --batch <file>` document
(`-` reads stdin), with an umbrella over them. It is atomic: every file is
written or none is. `--dry-run` previews.

```
---
handle: epic
title: Land the door rework
category: engine/doors
verify: run cargo test doors
---
Umbrella for the three door tasks.
---
handle: check
title: Fix the door check
parent: @epic
verify: run cargo test door_check
docs: docs/DESIGN.md#doors
---
The check reads the latch before the hinge.
---
title: Wire the check into close
parent: @epic
needs: [@check]
verify: run cargo test door_close
---
```

- Per task: `---`-fenced frontmatter, then the body. No `id:`; ids are
  minted.
- `handle:` is a local name. `@handle` stands for that task's id anywhere an
  id goes: `needs`, `parent`, `from`, `relates`, `answers`.
- A key is its schema name or the flag's spelling: `cat:`, `doc:`, `label:`
  and `from:` are taken for `category:`, `docs:`, `labels:` and
  `discovered-from:`. An unknown key refuses the whole batch and names every
  bad one.
- Values are as plain as the flags take: a title with `: ` in it needs no
  quoting.
- `director-question: <question>` files that task blocked on the question,
  as `block <id> --director` leaves one: `prime` leads with it, and `reopen
  <id> --answer` releases it. A `blocked-reason:` beside it is the block's
  prose. Every other task is filed open.

## Changing a task

`set <id>` edits fields without opening the file:

```
meshwork set mw-k7f3 --seq 40
meshwork set mw-k7f3 --verify 'run cargo test door_check'
meshwork set mw-k7f3 --docs docs/DESIGN.md#doors              # appends a link
meshwork set mw-k7f3 --docs docs/OLD.md#doors docs/DESIGN.md#doors   # replaces one
meshwork set mw-k7f3 --handoff @handoff.md
meshwork set mw-k7f3 --label perf --unlabel ui                # one on, one off
```

`--title`, `--body`, `--cat`, `--parent`, `--from`, `--to` and `--answers`
replace the value; `--relates` and `--label` append. `--unlabel` takes
off a label the task carries and refuses one it does not. A `--parent` that is the task or
sits under it is refused. An empty `--handoff` or `--body`
clears it. A retitle never renames the file. `--docs` never leaves a link
twice: appending one the task has changes nothing and says `is already
linked`, and replacing onto one drops the old link.

Edges, without opening the file:

```
meshwork dep add mw-k7f3 mw-9d2a      # mw-k7f3 now needs mw-9d2a
meshwork dep rm  mw-k7f3 mw-9d2a
```

The second id is the target; `dep add <a> --needs <b>` says the same. An
edge that closes a cycle is refused with the loop it would make; so is a
batch whose own tasks loop.

`attach <id> <file>` copies a file into `docs/meshwork/attachments/<id>/`
and records it on the task. It refuses to overwrite without `--force`.

A field no flag reaches is a hand-edit: `lint.md` first.
