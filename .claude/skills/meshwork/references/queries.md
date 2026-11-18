# Asking the store a question

Read this when the question is why a task is not ready, what sits under one,
what is blocked or how the store is flowing, or when a query has to go past
one table. A field lookup with `q` and a `search` are in SKILL.md.

| Question | Verb |
|---|---|
| What can be worked now? | `ready`. `--all` lifts the cap; `--cat <prefix>`, `--label <l>`, `--under <id>` and `--for <repo>` scope it. A row ends `(ready 12d)` once the task has been ready a day: since its last blocker closed, not since it was filed. |
| What became ready, and when? | `q "SELECT id, ready_since FROM attention WHERE ready_since IS NOT NULL ORDER BY ready_since"`. |
| Why is this task not ready? | `why <id>`: its open blockers, its placement, an umbrella's hidden live children. |
| What is blocked, and on what? | `blocked`. |
| What sits under this task? | `tree <id>`. |
| Was this filed before? Where is that phrase? | `search <term>`. |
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
- A script that gates on blockers asks `why` or `q`. It never lists ids.

```
meshwork q "SELECT id, title FROM tasks WHERE status = 'open' AND category LIKE 'engine/%'"
meshwork q "SELECT live_children FROM graph WHERE id = 'mw-k7f3'"
```

## `stats`

`stats [--window 28d]` leads with the weather lines `prime` prints, then
the tables behind them: weekly flow, close hazard, spans, lanes, placement.
