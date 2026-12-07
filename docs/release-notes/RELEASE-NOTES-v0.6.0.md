# meshwork v0.6.0

This release tries to reduce how often you have to step in and correct the agent: stop, finish it, ask me, not that one, etc.

It started by [analyzing](https://github.com/jbrjake/meshwork/blob/v0.6.0/docs/archive/CASE-STUDY-sessions-on-0.5.md) nearly 600 meshwork v0.5.x session transcripts. I had Claude look for sessions where I had to pop in to give the agents extra guidance and direction. Especially ones where I used meshwork-related keywords like 'task', or started getting snide, asking it 'um' and 'why'.

The idea was to find sessions where something went wrong, looking for where we could make meshwork better.

Here's what's new:

* Agents handle questions for their humans better
* meshwork now gives hints when starting and closing tasks, filing follow-ups, and dropping work
* meshwork offers ways to scope the queue down into smaller views

## questions for the meatbag

Agents aren't great about raising their hands to ask questions. A lot of the time they'll write a question down in the margins: a handoff, a closing comment, or a `block` reason. Places, naturally, you'll never look. They're 'notes to self' for the agent. When they read in those notes next session, decisions 'waiting on owner' justify their own deferral, and agents would silently move on to other work.

Now, questions like that have form and structure:

- `block <id> --director "<question>"` blocks a task where there's a question only you can answer.
- `prime` leads every session with the open questions and their age.
- `reopen <id> --answer "<your words>"` records your answer as a quoted comment and unblocks the task.
  - A plain `reopen` is refused.
- The `blocked` and `show` commands now list questions.
- You can query them in SQL as `tasks.director_question`.
- `lint` has a new `director-gate-in-prose` warning. It fires when a block reason or handoff says the work is waiting on you but there's no question tracked on the task.

```
questions to put to the director before any other work (1) — reopen <id> --answer "<their words>" records the reply:
- sa-sdd3g83 [0d] Ship 250ms as the default, or keep 1500ms and document the knob?
```

The questions live in a new `director-question:` key.

## scoping the queue

A lot of the time I'll give the agent a focus, something like "this session, just work documentation tickets".

`ready` took no filter, and `prime` always led with the top of the whole queue, so the focus meant nothing. Agents either ignored it or rebuilt the queue by hand in SQL.

Now, `ready` and `prime` take four flags, which can be combined:

- `--cat <prefix>` scopes to a category and everything beneath it
- `--label <label>` scopes to tasks carrying the label
- `--under <id>` scopes to a task and everything beneath it
- `--for <repo>` scopes to work tied to another repo

```
$ meshwork ready --cat docs --label p0
scope: --cat docs --label p0 — 1 of 4 ready (3 outside)
sa-yan4kxv  Write the spill postmortem
```

In `prime`, the scope applies to the `next →` block and the also-ready list. Everything else always covers the whole store.

## more hinting at `start`, `close`, `add`, and `drop`

- `start` names the task's linked docs and the command that prints them
- `start` lists other unfinished tasks that mention this one, or that it mentions, without needing explicit dependency edges
- `close` lists open tasks that were filed under the closed one, and any tasks that needed it done
- `add --from <id>` asks whether the new task is just `step <id>` with extra steps, like when it's already being worked or just closed
- `add` and `close` report a count of what the session's already filed and closed
- `drop` prints the way back, which is `reopen <id>`
  - `reopen` now restores a dropped task
- `drop` requires `--reason` for a task that's already in progress, or for a request to another repo
- `dep add` onto a request reports how blocking the task alters the queue, and how to make it non-blocking if the work can run now
- `prime` lists tasks that other sessions started and left in progress for > 24 hours
  - And hints to finish or release them
- `prime`'s `next →` shows the task's latest log line
- `prime` now recommends agents start wrapping up at 75% of their context window

```
$ meshwork close sa-16q4g4j
sa-16q4g4j doing→done (verify exit 0)
filed from it, still open (1):
  sa-0m0a18y  Sweep the wakeup interval as well as batch size
needed it (1):
  sa-73vxrj5  Fix spill batch sizing  [ready as of now — opened today]
this session: 6 filed, 1 closed
```

## consuming answered requests to other projects

0.5.0 made requests between repos visible. However, it left it difficult to understand the request's whole life cycle.

Now:

- `asks` sorts requests in and out by state and counts each: unanswered, being answered, and answered but not yet closed. For your own answered requests, it names which one to take next.
- `show` on a request prints what the answerer wrote: the answering task's last comment, or its handoff if it has no comments. `asks` shows it as one line under the row.
- `show <repo>#<id>` reads a task from another registered repo without leaving yours. A bare id with that repo's prefix works too.
- `close` on a request lists the tasks in your repo that are linked to it and haven't consumed the answer yet.

```
$ meshwork asks
asks in (0):
  (none)
asks out (1):
  0 unanswered · 0 being answered · 1 answered and not yet closed here
  sa-55fckbk  → governor  Expose the wakeup interval as a config knob  (0d)  answered-by governor#go-16q4g4j (done)
      | 2026-08-06T09:20Z [claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)] The knob is wakeup_ms in config/engine.toml. It defaults to 1500 and anything under 50 is clamped.
  next: sa-55fckbk — the oldest answered: read what it was told, adopt that, close it and commit before taking another
```

## flag rakes

The flag is `--cat`, but the batch key and the SQL column are both `category`. That footgun triggered ~200 times.

- `add --batch` reads `cat:`, `doc:`, and `label:` as `category:`, `docs:`, and `labels:`.
- A batch with unknown keys lists all of them in one message, and suggests the right key for a near miss. (It used to stop at the first one.)
- `q` handles `cat` and `to_repo` on `tasks`, and `src` and `dst` on `edges`.
- `tasks.parent_gid` is the parent `repo#id`, so it joins to `gid`.
- `labels`, `comments`, `log`, and `covers` each carry the task's bare `id` next to `gid`.
- Missing columns and functions now hint what you may be looking for. `answers` is an edge kind, a close time is `facts.done_at`, `labels` is a table, and `group_concat` is `string_agg`.

## verification and lint

- `children done` is a new `verify:` predicate for a parent task. It passes once every child is done or dropped, and a refused `close` lists the children that aren't baked.
- `lint <id>` shows one task's findings, and `lint --session` shows the findings for tasks the agent's session wrote to.
  - `--fix` follows the scope. `lint --fix <id>` repairs that one task and names what it left alone. (Previously `lint --fix` could only repair the whole store, archive bundling included.)
- `ready` shows how long each task has been ready, once that's a day or more.
- `lint` reports `ready-stale` for a task that has been ready longer than the triage age while tasks filed after it got started or closed.
  - `[decay] triage_days` in the store config sets the age. The default is 14.

## smaller additions

- A fourteenth view, `upstream`, lists tasks that other registered repos closed and that nothing in your repo links to. `prime` includes it in the weather when a repo you're waiting on has closed some since the last `prime`.
- The `attention` view has a `ready_since` column.
- `dep add A B` and `dep rm A B` work without `--needs`.
- `start` on a task the session already holds says so and exits 0.
- `block --reason` on a task that's already blocked replaces the reason.
- `set <id> --label <label>` adds a label to a task that already exists, and `--unlabel <label>` takes one off.
- Commands that write now lock the store while they do, so two sessions in the same checkout can't write over each other. A command waits up to 30 seconds for the one ahead of it, then gives up without writing anything.
- `scripts/demo.sh` demonstrates real work now. Its repro closes on the log its test run writes, and its fix closes on a test going green.

## the agent skill

The skill was reorganized. The page every session loads is now the rules, the loop most sessions run, and a table that points to a reference page for everything rarer. Which verbs count as "most sessions" was measured from real usage.

It also teaches the habits driving this release:

* Ask you questions in the sessions that raise them.
* Track corrections from you in meshwork where new sessions see them.
* Read a task's linked docs before starting it.
* Only block work on a request when it can't run without the answer.
* Take answered requests one at a time.
* If a session has a checklist tool, the task and its steps go on it.
* Release active tasks when wrapping up, so new sessions pick them up.

## security and data loss fixes

Before this release shipped, it got an adversarial [review](https://github.com/jbrjake/meshwork/blob/v0.6.0/docs/archive/REVIEW-v0.6.0.md). Everything it found is fixed.

- A task file that arrived by merge could run any command on your machine with no approval. A `verify:` like `run cargo test package=--config <file>` handed `cargo` a flag, and `start` and `close` ran it. A `package=` or `target=` value that starts with a dash is now refused.
- `q` could write files. `COPY … TO` replaced a file on disk and `CREATE TABLE` ran too, under a command the skill lets agents run without asking. `q` and `portfolio q` now refuse SQL that isn't a read.
- `close` erased any comment or handoff another session wrote to the task while its verification command was running.
- `set --body` deleted a task's log and comments when the old description had a code fence that was never closed. `add` and `set` now refuse a description like that.
- `lint --fix` deleted a task file that had a duplicate id and a filename that didn't start with the id, like a copy made by hand. It now renames the copy and gives it a new id.
- A command given only the store's id prefix, like `drop sa`, acted on the first task in the store. It now says the id isn't found.
- `set --verify` on a `verify:` that spanned several lines left the old lines in place, so the task had both.
- A clean `git merge` could damage a task with no error. A docs link from one side landed under a different field, and two handoffs ran together as one. Those merges now leave a duplicate key, which `lint` reports and `lint --fix` repairs.
  - Also, `lint --fix` used to break the file when the duplicated key was a list. It now joins the two lists.
- A dependency loop made `lint` and `stats` hang. `dep add` and `add --batch` now refuse a dependency that closes a loop.
  - `set --parent` refuses one too. `tree` crashed on a task that was its own parent.
- The plugin's session-start hook moved a project to the new release even when it couldn't save the binary, which broke every command. A failed save now changes nothing.
  - A partial download left in `~/.meshwork/versions/` was trusted from then on. The hook now runs the binary first, and fetches it again if it doesn't run.

## fixes

- The plugin's session-start hook mistook a permission rule that mentions `prime` for a project hook that runs it, and printed no digest.
- `stats` and `prime` had the two request directions swapped. Your own outbound requests now read "owed to me", and inbound ones "owed by me".
- A regex with a comma in it, like `/[0-9]{2,3}/`, was cut in half inside `all(…)` and refused.
- `add --batch` crashed on a key with no colon. It's now refused with a message.
- `q` refused `id IN (SELECT id FROM labels …)` with a raw engine error, and did the same over `comments`, `log`, and `covers`. Those tables have an `id` column now, so the query runs.
- A subquery that names a column its table doesn't have also got a raw engine error. It now says which name, which table lacks it, and which columns the table does have.
- `prime`'s first line had nothing after the dash for a store with no tasks. It now says `no tasks`.
- `set --docs` on a task with an inline `docs: [a]` list wrote invalid markdown. It now rewrites the list, and links don't get duped.
- `import todo` ends by printing a command to archive the old TODO.md, which failed in repos with no `docs/archive/`. It makes the directory first now.
- The skill's description told sessions to look for a `meshwork/` directory and a digest starting `meshwork —`. It now says `docs/meshwork/` and your repo's name.

## getting it

The plugin tracks the newest tag: run `/plugin install meshwork@jbrjake` on a new machine, or the plugin's update command where it's already installed. The next session in each pinned project then moves it to v0.6.0.

The hook downloads the macOS and Linux binaries. On Windows, fetch the binary by hand.

darwin arm64, linux arm64/x86_64, windows x86_64. Pin: put `v0.6.0` in `.meshwork-version`; install to `~/.meshwork/versions/v0.6.0/` (see the meshwork adoption skill).
