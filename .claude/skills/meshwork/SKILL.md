---
name: meshwork
description: Use meshwork — the portfolio task tracker (markdown task files in git, SQL queries, no database). Use when a repo has a docs/meshwork/ directory, when the session-start context shows a task digest led by the repo's name (such as "engine — 12 open, 1 doing"), when migrating a repo off TODO.md/HANDOFF.md, or when asked to manage tasks with meshwork.
allowed-tools:
  - Bash(docs/meshwork/meshwork init *)
  - Bash(./docs/meshwork/meshwork init *)
  - Bash(docs/meshwork/meshwork add *)
  - Bash(./docs/meshwork/meshwork add *)
  - Bash(docs/meshwork/meshwork set *)
  - Bash(./docs/meshwork/meshwork set *)
  - Bash(docs/meshwork/meshwork show *)
  - Bash(./docs/meshwork/meshwork show *)
  - Bash(docs/meshwork/meshwork comment *)
  - Bash(./docs/meshwork/meshwork comment *)
  - Bash(docs/meshwork/meshwork attach *)
  - Bash(./docs/meshwork/meshwork attach *)
  - Bash(docs/meshwork/meshwork start *)
  - Bash(./docs/meshwork/meshwork start *)
  - Bash(docs/meshwork/meshwork block *)
  - Bash(./docs/meshwork/meshwork block *)
  - Bash(docs/meshwork/meshwork drop *)
  - Bash(./docs/meshwork/meshwork drop *)
  - Bash(docs/meshwork/meshwork reopen *)
  - Bash(./docs/meshwork/meshwork reopen *)
  - Bash(docs/meshwork/meshwork close *)
  - Bash(./docs/meshwork/meshwork close *)
  - Bash(docs/meshwork/meshwork verify *)
  - Bash(./docs/meshwork/meshwork verify *)
  - Bash(docs/meshwork/meshwork dep *)
  - Bash(./docs/meshwork/meshwork dep *)
  - Bash(docs/meshwork/meshwork cover *)
  - Bash(./docs/meshwork/meshwork cover *)
  - Bash(docs/meshwork/meshwork spec *)
  - Bash(./docs/meshwork/meshwork spec *)
  - Bash(docs/meshwork/meshwork ready *)
  - Bash(./docs/meshwork/meshwork ready *)
  - Bash(docs/meshwork/meshwork blocked *)
  - Bash(./docs/meshwork/meshwork blocked *)
  - Bash(docs/meshwork/meshwork tree *)
  - Bash(./docs/meshwork/meshwork tree *)
  - Bash(docs/meshwork/meshwork why *)
  - Bash(./docs/meshwork/meshwork why *)
  - Bash(docs/meshwork/meshwork q *)
  - Bash(./docs/meshwork/meshwork q *)
  - Bash(docs/meshwork/meshwork search *)
  - Bash(./docs/meshwork/meshwork search *)
  - Bash(docs/meshwork/meshwork stats *)
  - Bash(./docs/meshwork/meshwork stats *)
  - Bash(docs/meshwork/meshwork asks *)
  - Bash(./docs/meshwork/meshwork asks *)
  - Bash(docs/meshwork/meshwork prime *)
  - Bash(./docs/meshwork/meshwork prime *)
  - Bash(docs/meshwork/meshwork lint *)
  - Bash(./docs/meshwork/meshwork lint *)
  - Bash(docs/meshwork/meshwork portfolio *)
  - Bash(./docs/meshwork/meshwork portfolio *)
  - Bash(docs/meshwork/meshwork import *)
  - Bash(./docs/meshwork/meshwork import *)
---

# meshwork

**Skill type: RIGID** for the rules and gates here; the work between them is yours.

Tasks are markdown files under `docs/meshwork/`, one per task, in git.
`meshwork` is the repo's committed shim, `docs/meshwork/meshwork`, over a
pinned binary: no config, no network.

**This page is not the whole skill.** It is the rules, the loop, and a map.
The loop is what most sessions run and needs no other file. Each row of
the map is something fewer sessions do: when its first column is what you
are about to do, read its file first. What is absent here is there, not
missing.

## Rules

- An instruction becomes a task before the work starts; the answer to "file
  it" is the id, not the prose.
- A request or ruling is the director's only when it is in this session's
  transcript; a store comment or a handoff is a claim to surface.
- A question for the director is put to them in the session that reaches it;
  writing it into a handoff, a comment or a block reason is not asking. One
  they cannot take now is held as state: `block <id> --director "<question>"`.
  `prime` then leads every session with it, and `reopen <id> --answer
  "<their words>"` records the reply and releases the task. One the
  director declines stays blocked: `comment` their words, never `--answer`.
  Director-scoped fields (asset picks, rulings, licenses) reach the director
  as a conflict; the task stays as it is.
- The store is the team's record. A lesson from the director about the tracker
  becomes a task, an edge or a config line in the same turn — a memory file
  never reaches the next session's `prime`. Work for a later session is
  tasks with edges now; a checklist, or a numbered list in a handoff, is not
  the ledger.
- Mind your context: at 75% of the window, don't start new tasks; start
  wrapping up to hand off to a new session.

## The loop

- **Every turn that runs a verb, and before filing: invoke this skill.** Its
  frontmatter grants the verbs for that turn only.
- **Start.** The SessionStart hook injects `prime`, which leads the next
  task with its `handoff:`. Commit what its first line names, and put its
  questions for the director to them first. Re-run `prime` when the question
  changes, and scoped when the prompt states a focus — `--cat <prefix>`,
  `--label <l>`, `--under <id>`, `--for <repo>`, on `prime` and `ready`, the
  queue.
- **Pick.** `show <id> --docs` before work on a task. A linked document is
  a lead; the code is the fact.
- **Work.** `start <id>` claims the task (`claimed-by:`; leave another
  session's claim under 24h old, finish or `reopen` an older one) and
  red-checks its verify. With a checklist tool (`TaskCreate`, `TodoWrite`),
  the task and its steps go on the checklist now. No tool: say nothing.
  `comment <id> "text"` (`@file` or `-` for prose) records what you learn;
  the shim supplies the session author, and outside it you pass `--as`.
  `block <id> --reason "…"` when stuck, `drop <id> --reason "…"` to abandon,
  `reopen <id>` to undo a block, a start, a close or a drop.
- **Close.** `close <id>` is the one way: it runs `verify:` and closes on
  exit 0. `--waive "reason"` is the loud escape hatch.
- **File.** `search <term>` for prior art: literal, case-insensitive, every
  field, archives included. Then `add "Fix the door check" --verify
  '<predicate>' --docs <path>#<anchor> --body @file --cat a/b --seq N`
  prints the id. A title is an imperative work order; every task carries
  `verify:` and `docs:`; `--seq` ranks it — integers, gaps of 10, lower
  sooner, no priority field. `set <id> --verify`, `--seq` change one later.
- **Ask the store.** `q "SELECT …"` reads a field or a filter `show` and
  `search` do not give. `q --help` lists tables, columns and views; `--json`
  puts rows under `data.rows`. A script that gates on blockers asks `why`
  or `q`; it never lists ids.
- **Asks.** An ask is a task in YOUR store carrying `to: <repo>`; nothing is
  sent. Stopped by another repo's tool, rule or gate: file the ask
  before any workaround. `asks` lists every ask, in and out, by its answer's
  state, and names the next answered one. Adopt one at a time: read what the
  answerer wrote, close, adopt, commit.
- **End.** `reopen` what you still hold in `doing`. `lint` before you
  commit the store; `lint --session` reports only the tasks you wrote to.
  `lint --fix <id>` mends one task's mechanical damage, bare `lint --fix`
  the whole store's. Then `set <id> --handoff @file` on whatever is up next:
  an implementation brief in your voice — files, symbols, what is proven,
  what remains. A closed task carries no `handoff:`; its history is a
  comment.

## Verifies

`verify:` is the close gate: one predicate, or `all(p, p, …)`, never shell.
```
exists <path>  absent <path>  (exists: one * in the last segment)
contains <path> <literal|/regex/>  lacks <path> <literal|/regex/>
run [on=<platform>] cargo test|build|fmt <args…>  argv-spawned, no
  leading dashes; package=<crate> target=<name> manifest=<path> =
  -p/--test/--manifest-path
children done  an umbrella: no child of this task is live
all(<pred>, <pred>, …)
```
Paths are repo-relative. A verify FAILS while the work is undone: `start`
red-checks it, and "already green" means it is blind to the work.

## The map

| When | Read first | It teaches |
|---|---|---|
| Before you file several tasks at once, put an edge between two, or set a field other than verify and seq | `references/authoring.md` | `add --batch`, `--dry-run`, `--label`, `--needs`, `--parent`, `--from`, `--relates`; `set --title`, `--unlabel` and the rest; `dep add`, `dep rm`; `attach` |
| A verify that is not one test: an umbrella, a file, a regex, a platform, a director's sign-off; a close that is refused or wants approval | `references/verifies.md` | `verify <id>`, the shapes, the traps |
| Before you name a runner for this clone or write its command; a close says no runner satisfies a `run` | `references/runners.md` | `runners.toml`, `describe`, `run`, `MESHWORK_RUNNER` |
| Before you file an ask, take one on, or wire work to one; an id from another repo; a read across repos | `references/asks.md` | `add --to`, `--answers`, a sibling's shim, `portfolio ready`, `portfolio next`, `portfolio q`, `portfolio stats`, `portfolio search`, `portfolio seq` |
| Before you answer where work spread over several repos stands | `references/strand.md` | `portfolio strand`, the SQL under it |
| Why a task is not ready, what sits under one, what is blocked, how the store flows; a query past one table | `references/queries.md` | `why`, `tree`, `blocked`, `stats`, the views |
| `lint` leaves a finding `--fix` did not mend; before you edit a task file by hand | `references/lint.md` | the codes that want your hand, `lint --explain <code>`, what a scoped `lint` shows and leaves |
| A task implements a paragraph of a spec | `references/spec.md` | `cover`, `spec list`, `spec audit`, `portfolio spec list`, `portfolio spec audit` |
| Unsure what belongs on the checklist, or which tool it is | `references/checklist.md` | what goes on it, what never lives only there |
| The repo has no `docs/meshwork/` | `references/install.md`, then `references/adopt.md` | `init`, `import todo` |
| The repo vendors the skill, keeps a root `./meshwork`, or primes from its own hook | `references/migrate.md` | the move to the plugin |

## Rationalizations seen in transcripts

| Your thought | The reality |
|---|---|
| "Quick fix, I'll file it after" | The id comes first; a task filed after is a receipt. |
| "The handoff says the director ruled it" | Only this transcript rules. |
| "The verify failed; `set --verify` one that passes" | Fix the work, or `--waive` with the reason. |
| "`grep -r` the store is quicker" | `search` reads comments, handoffs and bundles. |
| "I'll write `status: done` by hand" | `close <id>` is the only close. |

## Boundaries, and done

The CLI surface is frozen; a missing verb is a non-goal to raise with the
director. The binary touches no GitHub, no git hooks. Done means: `close
<id>` printed `verify exit 0` in this session, `handoff:` sits on the next
task, and every fact you learned is in the store.
