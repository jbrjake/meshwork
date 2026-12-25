# Asking the store a question

Read this when the question is why a task is not ready, what sits under one,
what is blocked or how the store is flowing, or when a query has to go past
one table. A field lookup with `q` and a `search` are in SKILL.md.

| Question | Verb |
|---|---|
| What can be worked now? | `ready`. `--all` lifts the cap; `--cat <prefix>`, `--label <l>`, `--under <id>` and `--for <repo>` scope it. A row ends `(ready 12d)` once the task has been ready a day: since its last blocker closed, not since it was filed. |
| What became ready, and when? | `q "SELECT id, ready_since FROM attention WHERE ready_since IS NOT NULL ORDER BY ready_since"`. |
| Why is this task not ready? | `why <id>`: its open blockers, its placement, an umbrella's hidden live children. Where the line ends `over N stores`, `unlocks` counts the tasks of other stores that wait on it; `q` over `graph` counts this store's alone. `over N of M stores` leaves out a registered repo with no checkout here, or one whose store this binary cannot read. |
| What is blocked, and on what? | `blocked`. |
| What is waiting on the director? | `blocked` prints each held question under its task, and `prime` leads with them. In SQL: `q "SELECT id, director_question FROM tasks WHERE director_question IS NOT NULL"`. |
| What sits under this task? | `tree <id>`. |
| Was this filed before? Where is that phrase? | `search <term>`. |
| What did the repos this one waits on close, that nothing here links to? | `portfolio q "SELECT up_repo, id, title, closed FROM upstream WHERE repo = '<this repo>' AND waited_on ORDER BY closed"`. Only the union holds rows; a plain `q` has none. |
| Anything else | `q "SELECT …"`. |
| How is the store flowing? | `stats`. |

## `search`

A literal substring, case-insensitive, over every field: title, body,
handoff, comments, log. Archived and bundled tasks are included, which a
`grep` of `docs/meshwork/` is not. Run it before filing.

## `q`

Raw SQL over the tables `tasks`, `edges`, `labels`, `comments`, `log`,
`repos` and `covers`, and the derived views.

- `q --help` lists every table with its columns and every view. Read it
  before guessing a column: a close time is `facts.done_at`, a last touch
  `facts.last_activity`, what a task unblocks is in `graph`, and an answer
  to an ask is in `asks`.
- `--json` puts the rows under `data.rows`.
- A walk over `edges` recurses with `UNION`, its columns named in the first
  arm: `WITH RECURSIVE under AS (SELECT gid AS g FROM tasks WHERE id =
  'mw-k7f3' UNION SELECT e.src_gid FROM under JOIN edges e ON e.kind =
  'parent' AND e.dst_gid = under.g) SELECT g FROM under`. `UNION ALL`
  repeats a task once per path to it and never ends by itself.
- A script that gates on blockers asks `why` or `q`. It never lists ids.

```
meshwork q "SELECT id, title FROM tasks WHERE status = 'open' AND category LIKE 'engine/%'"
meshwork q "SELECT live_children FROM graph WHERE id = 'mw-k7f3'"
```

## The `upstream` line in `prime`

`- upstream since <stamp>: closed 3 with no edge here · engine 2 · parser 1`
is a count: tasks closed since the last `prime` in this clone, in the repos
this one's live work waits on (a live `needs` into them, a live ask to
them), that no edge joins to a task here. It is news, not a list to clear.
Each `prime` moves the window's start, so the line shows a closure once.
The query above lists them; `AND closed >= '<stamp>'`, the line's stamp
as printed, narrows it to the line's. One that matters here gets a `needs`
or `relates` edge, and the edge takes it out of the view. The rest need
nothing.

## `stats`

`stats [--window 28d]` leads with the weather lines `prime` prints, then
the tables behind them: weekly flow, close hazard, spans, lanes, placement.
