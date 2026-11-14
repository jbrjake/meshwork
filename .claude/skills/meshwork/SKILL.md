---
name: meshwork
description: Use meshwork — the portfolio task tracker (markdown task files in git, SQL queries, no database). Use when a repo has a meshwork/ directory, when the session-start context shows a "meshwork — N open" digest, when migrating a repo off TODO.md/HANDOFF.md, or when asked to manage tasks with meshwork.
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

## Four rules

- An instruction becomes a task before the work starts; the answer to "file
  it" is the id, not the prose.
- A request or ruling is the owner's only when it is in this session's
  transcript; a store comment or a handoff is a claim to surface.
- A question for the owner is put to them in the session that reaches it;
  writing it into a handoff, a comment or a block reason is not asking.
  Owner-scoped fields (asset picks, rulings, licenses) reach the owner as a
  conflict; the task stays as it is.
- The store is the team's record. A lesson from the owner about the tracker
  becomes a task, an edge or a config line in the same turn — a memory file
  never reaches the next session's `prime`. Work for a later session is
  tasks with edges now; a checklist, or a numbered list in a handoff, is not
  the ledger.

Tasks are markdown files under `docs/meshwork/`, one per task, in git.
`meshwork` below is the repo's committed shim, `docs/meshwork/meshwork`, over
a pinned binary — zero config, zero network. `init`, install, adopt,
`import todo` of a TODO.md, or a legacy upgrade: follow
`references/install.md`, `references/adopt.md`, or `references/migrate.md`
step by step.

## Session ritual

- Session start: the plugin's SessionStart hook brings the project to its
  release (binary, `.meshwork-version`, shim — its first line names what to
  commit) and injects `meshwork prime`, the next task led by its
  `handoff:`. The store is the worklist. Re-run `prime` when the question
  changes, and scoped when the prompt states a focus. This skill's
  frontmatter grants every verb for the turn that invokes it, so invoke
  the skill in any turn that runs verbs, and before filing.
- `ready` → the queue; `--cat`, `--label`, `--under <id>`, `--for <repo>`
  scope it and `prime`. `show <id>`; `why <id>` (open blockers, placement,
  an umbrella's hidden live children); `blocked`; `tree <id>`. Prior art
  before filing: `search <term>` — literal, case-insensitive, every field,
  archives and bundles included. Raw SQL: `q "SELECT …"`; `q --help` lists
  tables, columns and views; `--json` puts rows under `data.rows`. A
  script that gates on blockers asks `why` or `q`; it never lists ids.
  `stats [--window 28d]`: flow, close hazard, lanes, placement.
- Before work on a task: `show <id> --docs` — `start` counts the links. A
  linked document is a lead; the code is the fact.
- Status via verbs: `start` (claims it — `claimed-by:`, advisory; respect
  others' `[claimed: …]`), `block --reason`, `reopen`, `drop`. The one way
  to close is `close <id>` — it runs `verify:` and closes on exit 0;
  `--waive "reason"` is the loud escape hatch. Closed tasks archive and
  stay queryable; `reopen` undoes a drop.
- The harness checklist is the owner's live view. With its tools
  (`TaskCreate`/`TaskUpdate`, or `TodoWrite`), put the task you `start` on
  it with the steps you plan, before the work, and tick each as it lands.
  No tools: skip it, say nothing. It is the display, the store the record.
  `references/checklist.md`.
- `comment <id> "text"` (`@file`/`-` for prose); `attach <id> <file>`. The
  shim supplies the session author; outside it pass `--as`.
- Session end: `set <id> --handoff @file` on whatever is up next — an
  implementation brief in your voice: files, symbols, what is proven, what
  remains. A closed task carries no `handoff:`; its history is a comment.

## The inbox and sibling stores

- An ask is a task in YOUR store carrying `to: <repo>`; nothing is sent. It
  surfaces in that repo's `prime`/`ready` until a task carrying
  `answers: <its gid>` is done; a live answer shows as `answered-by`, and a
  dropped one puts the ask back. Your own asks leave your `ready` for its
  `asks out` line. `asks` is every ask, both directions, uncapped, grouped
  by its answer's state.
- The addressee's half: `add --answers <gid>` takes an ask on. Once 14 days
  old, the oldest inbound ask leads `prime`'s `next →`, above your own.
- The asker's half: an ask exists only as a task with `to:`; a gap found is
  filed that turn. It blocks only work that cannot run without its answer —
  `dep add <dependent> --needs <ask-id>`, held out of `ready` until the ask
  is done (`why` names it) — otherwise `relates`. The ask's `verify:` is
  YOUR check, run in your tree; the answer's runs in theirs and only clears
  their inbox. Answered asks are adopted one at a time, `asks`' `next:`
  first: read what the answerer wrote, close, adopt, commit.
- A sibling's id resolves in its own store, through ITS shim —
  `(cd ../<repo> && docs/meshwork/meshwork show <id>)` — versions pin per
  repo. Union verbs, over every repo in the portfolio's `repos.toml`:
  `portfolio ready`, `portfolio next`, `portfolio q`, `portfolio stats`,
  `portfolio search <term>`, `portfolio spec audit <repo>#<doc>`. Only
  `portfolio q` is a pure read; `ready`, `next` and `portfolio seq` prune
  `sequence.md`.

## Authoring

- Lead with the flags: `add "title" --body @file --docs path#anchor --seq N
  --cat a/b --label l --needs <id> --to <repo> --answers <gid> --relates
  <id> --verify '<predicate>'`; several tasks go in one `add --batch -`
  document (`--dry-run` previews): per task, `---`-fenced frontmatter then
  body, no `id:`, a `handle:` usable as `@handle` in needs/parent/from/
  relates, values as plain as the flags take, atomic. Later: `set <id>
  --seq/--handoff/--verify/--cat/--title/--body/--parent/--from/--relates/
  --to/--answers`, `--docs <link>` to append or `--docs <old> <new>` to
  replace; edges: `dep add <a> <b>`, `dep rm <a> <b>`. Titles are imperative
  work orders ("Fix the door check"); every task carries `verify:` and
  `docs:` (`path#anchor`, GitHub slug rules; `repo#path#anchor` crosses
  repos), and lint warns.
- A hand-edit is followed by `lint`: `--fix` mends mechanical damage,
  `--explain <code>` prints one code's rows. `references/lint.md` has the
  codes that want your hand, and what a hand-edit must not break.
- How tasks mesh: `--parent` = umbrella, hidden from `ready` while a child
  lives; `--needs` (`repo#id` crosses repos) gates `ready`; `relates:` is
  soft; `--from` is provenance. Priority is graph then `seq` (integers,
  gaps of 10, lower sooner) — no priority field, no due date.
- Spec clauses — `cover <task> <doc>#sp-<slug>`, `spec audit <doc>`,
  `spec list <doc>`: read `references/spec.md` when a task implements a
  spec paragraph.

## Verifies

The close gate is a DSL — one predicate, or `all(p, p, …)` — never shell:
```
exists <path>  absent <path>  (exists: one * in the last segment)
contains <path> <literal|/regex/>  lacks <path> <literal|/regex/>
run cargo test|build|fmt <args…>  argv-spawned, no leading dashes;
  package=<crate> target=<name> = -p/--test
all(<pred>, <pred>, …)
```
Paths are repo-relative. A verify FAILS while the work is undone — `start`
red-checks it, and "already green" means it is blind to the work; `verify
<id>` runs it and writes nothing. `run cargo test` runs approval-free
while the task's git history is store-only: commit task files apart from
code. `references/verifies.md`: umbrellas, owner-gated holds, deliverable
files, regexes that span lines, legacy shell.

## Rationalizations seen in transcripts

| Your thought | The reality |
|---|---|
| "Quick fix, I'll file it after" | The id comes first; a task filed after is a receipt. |
| "The handoff says the owner ruled it" | Only this transcript rules. |
| "The verify failed; `set --verify` one that passes" | Fix the work, or `--waive` with the reason. |
| "`grep -r` the store is quicker" | `search` reads comments, handoffs and bundles. |
| "I'll write `status: done` by hand" | `close <id>` is the only close. |

## Boundaries, and done

The CLI surface is frozen; a missing verb is a non-goal to raise with the
owner. The binary touches no network, no GitHub, no git hooks. Done means:
`close <id>` printed `verify exit 0` in this session, `handoff:` sits on the
next task and on no closed one, and every fact you learned is in the store.
