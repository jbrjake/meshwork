# Asks, and other repos' stores

Read this before you file an ask, take one on, or wire work to one; when an
id belongs to another repo's store; before a read across repos. Listing asks
and adopting an answered one are in SKILL.md.

## What an ask is

An ask is a task in YOUR store carrying `to: <repo>`. Nothing is sent and
nothing is written in the other repo. It surfaces in that repo's `prime` and
`ready` until a task there carrying `answers: <its gid>` is done. A live
answer shows as `answered-by`; a dropped answer puts the ask back.

Your own asks leave your `ready` for its `asks out` line: the work is owed
elsewhere. `asks` lists every ask, both directions, uncapped, grouped by its
answer's state.

## You are asked

- `add "…" --answers <gid>` takes the ask on, as a task of yours.
- Once an inbound ask is 14 days old, the oldest leads `prime`'s `next →`,
  above your own work.
- Your answer's `verify:` runs in your tree and clears your inbox. Whether
  it settled the ask is the asker's check.

## You are asking

- An ask exists only as a task with `to:`. A gap you find in another repo is
  filed that turn: `add "…" --to <repo> --verify '<your check>'`.
- The ask's `verify:` is YOUR check, run in your tree.
- A new ask blocks only work that cannot run without its answer:
  `dep add <dependent> --needs <ask-id>` holds that task out of `ready`
  until the ask is done, and `why` names it. Otherwise the edge is
  `relates`.
- Answered asks are adopted one at a time, starting with the one `asks`
  names on its `next:` line: read what the answerer wrote, close, adopt,
  commit. `show <ask>` prints the answering task's last word under
  `answered-by`.

## A sibling's task

`show <repo>#<id>` reads a sibling's task from here, and so does the bare
id when its prefix is the sibling's. The first line names the repo it was
read from; `--docs` and `--json` work as they do at home. It only reads.

Every other verb on a sibling's task runs in its own store, through ITS
shim. Versions pin per repo, so beyond that one read, never run your
binary on their store:

```
(cd ../<repo> && docs/meshwork/meshwork why <id>)
```

## Every repo at once

The union verbs read every repo in the portfolio's `repos.toml`:

| Verb | Reads |
|---|---|
| `portfolio q "SELECT …"` | raw SQL over the union. The only pure read among the queue verbs. |
| `portfolio ready` | what is ready in every registered repo. |
| `portfolio next` | the first task by the total ordering: `sequence.md`, then the registry, then each repo's own. |
| `portfolio stats` | `stats`' tables over the union, one pulse row per repo. |
| `portfolio search <term>` | `search` across every registered store. |
| `portfolio strand <repo>#<id>… --label <l>` | where work that crosses repos stands, read from root tasks and labels: `strand.md`. A pure read. |
| `portfolio spec list <repo>#<doc>`, `portfolio spec audit <repo>#<doc>` | every store's pins on one document: `spec.md`. |
| `portfolio seq` | renumbers `seq` weights when the gaps run out. |

`portfolio ready`, `portfolio next` and `portfolio seq` prune satisfied
entries from `sequence.md` on every run. For a look at the queue that must
change nothing, use `portfolio q`.
