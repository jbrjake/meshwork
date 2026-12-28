# meshwork v0.6.1

This release has bug fixes from analysis of my usage of 0.6.0, plus two features so small they're not worth a minor point bump:

* You can now give meshwork a prioritized list of your hosts, and tasks can require verifications to run on different kinds of hosts, reducing load on your dev box and validating cross-platform tasks.
* The new `portfolio strand` command traces task trees that span repos.

## remote runs

A `run` used to always execute on the machine you were on. A test that only passes on Linux couldn't close a task from a Mac. And every verification had to run on your dev box, even if you had another build box available to share the load.

Now, a `run` verification can say what it needs, and each clone says which boxes it can reach.

```
verify: run on=ubuntu-x86_64-24.04+ cargo test spill::batch
```

- `on=` goes between `run` and the tool. Platform, architecture, version range. `on=macos` and `on=linux-aarch64` work too.
- Each clone lists its runners in `docs/meshwork/.cache/runners.toml`.
- `close`, `verify`, and `start` send the `run` to the first runner listed that fits and is up. The machine you're on is tried last.
  - A runner that's down is passed over for the next one that fits, with a note.
  - Once a clone lists runners, a `run` with no `on=` defaults to the first runner.
- A close that ran on another box says where it ran, and the task's log keeps it.

```
$ meshwork close en-sy0a6yg
en-sy0a6yg doing→done (verify exit 0)
ran on linux-box (ubuntu-x86_64-24.04)
this session: 1 filed, 1 closed
```

- `lint` has a new `verify-no-runner` warning for tasks when no matching runner is available.
  - `add --verify` and `set --verify` note it too.
    - (They still write the task, since another clone may have the box.)
- `start` says when its check couldn't run anywhere, but still lets you begin the task while you figure it out.
- `MESHWORK_RUNNER=<name>` holds a session's runs to one runner. `MESHWORK_RUNNER=here` keeps them on the machine.

The README's "remote runs" section has an example file. The skill has a new page on writing the command that reaches a box.

Also new in `run`: `manifest=<path>` lets you provide the `--manifest-path` for tests that live in a second workspace. It can't name a crate inside `docs/meshwork/`.

## `portfolio strand`

Meshwork encourages you to compartmentalize your projects, which naturally leads to work that has to touch several repos. An umbrella task in one project can have children that wait on tasks in two other projects. It used to take a string of `portfolio q` calls to see where things stood.

Now, `portfolio strand` reads it in one swell foop. Give it root tasks as `<repo>#<id>`, labels with `--label <label>`, or both.

```
$ meshwork portfolio strand engine#en-8r3y9nf
strand engine#en-8r3y9nf — 8 tasks in 3 stores, 8 live
by store (open doing blocked · done dropped):
  bench     1 0 0 · 0 0
  engine    6 0 0 · 0 0
  governor  1 0 0 · 0 0
umbrellas (1; children done of all):
  engine#en-8r3y9nf  0/5 · waits on bench 1, governor 1  Ship spill v2
ready blockers (2; waiting · place in its store's queue · claim):
  governor#go-16n0a95  2 · 1/1 · unclaimed  Expose the wakeup interval as a config knob
  bench#be-yz7h7g1  1 · 1/1 · unclaimed  Add a spill workload to the suite
asks (1 live): unanswered 1
```

- It takes in everything filed under a root or carrying a label, plus every unfinished task those need, in any registered repo.
- "ready blockers" are tasks a session could start now that the rest waits on, most waited-on first.
- Each of the four tables is one SQL statement. The skill publishes them, so a session can change one and run it under `portfolio q`.

## counts that see other repos

`why` and `prime` used to only count the tasks waiting on a task in their own repo. A task that other repos were waiting on looked like it unblocked nothing.

Now, in a portfolio-registered repo:

- `why` counts the tasks waiting in every project, and says how many repos it read.
- `prime`'s `unlocks most` uses the same count.
- `prime`'s `owed to others` counts tasks that other repos' open tasks need. It used to say 0 whatever was waiting.
- `why --json` gains `needed_by_open`, `needed_by_foreign`, and `stores`.

```
$ meshwork why go-16n0a95
go-16n0a95: nothing blocking — every hard dep is done/dropped
placement: place unranked · inherit unranked · unlocks 3 (depth 1) · lane engine#en-23xz2nj (4 tasks) · over 3 stores
```

On v0.6.0 the same task read `unlocks 1`.

## refinements to director questions

- `add --batch` now blocks a task that carries `director-question:`, the way `block --director` does.
- `lint` has a new `question-unheld` warning for a task that has a question and isn't blocked.
- `lint`'s `director-gate-in-prose` now reads a task's description too.

```
en-f2r565q
  docs/meshwork/en-f2r565q-pick-the-default-wakeup-interval.md
  blocked — a question for the director; prime leads with it until it is answered: reopen en-f2r565q --answer "<their words>"
en-b7sqzdy
  docs/meshwork/en-b7sqzdy-document-the-wakeup-knob.md
this session: 2 filed, 0 closed
```

## enhancements to the agent skill

- New reference pages were added for runners and for `portfolio strand`.
- Something only you can do, like a release or an approval, is now held with `block --director`, the same as a question.
- A question you decline to answer stays blocked, and your words go in a comment.
- When another repo's tool, rule, or gate stops a session, it files the request before trying a workaround.
- A query that walks `edges` recurses with `UNION`, so it ends when it covers them all.

## `q` fixes

- `SIMILAR TO '%x%'` now prints a note saying to use `LIKE` instead, rather than silently returning nothing.
- A recursive CTE with a column list, like `WITH RECURSIVE tree(g)`, was refused inside its own recursive part with no hint. The refusal now hints with the name the column has there.
- `q --json` returned some numbers as strings, like `length()` and `row_number()`. They're numbers now.

## a security fix

`docs/meshwork/.cache/trusted-verifies` records which shell commands you've approved in a clone. It's gitignored, but `git add -f` gets past that. A merged branch that carried the file along with a task had the task's shell command run at `close`, with **no approval requested**.

meshwork now refuses to read that file, or `runners.toml`, when git tracks them. `lint` reports a new error, `cache-tracked`, and hints the `git rm` call to untrack and delete it.

## assorted other fixes

- A `contains` or `lacks` pattern that isn't a valid regex was accepted by `add` and passed `lint`. It's now refused, and `lint` reports existing ones as `verify-malformed`.
- `close` waited on any process its verification command left running, like a build daemon or a kept-open ssh connection. It now returns when the command itself exits.
- A verification command that hit its time limit was killed, but whatever it had started kept running. Now all of it is killed.
- With several repos in a portfolio, if one's store couldn't be read it hid every request from every other repo. Now only the unreadable repo is left out.
- `lint`'s `verify-self-satisfying` warned about a date pattern that writes the year as a class, like `20[0-9]{2}-`. It now reads that as a date, as it does `2026-`.

## getting it

The plugin tracks the newest tag: run `/plugin install meshwork@jbrjake` on a new machine, or the plugin's update command where it's already installed. The next session in each pinned project then moves it to v0.6.1.

Coming from 0.5.x, a project also picks up everything in v0.6.0. That includes `lint`'s `ready-stale` warning, which you may see for the first time.

The hook downloads the macOS and Linux binaries. On Windows, fetch the binary by hand.

darwin arm64, linux arm64/x86_64, windows x86_64. Pin: put `v0.6.1` in `.meshwork-version`; install to `~/.meshwork/versions/v0.6.1/` (see the meshwork adoption skill).
