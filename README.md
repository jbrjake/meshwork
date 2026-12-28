# meshwork

**for when you make a real mesh out of things**

An opinionated todo list for clankers. Tasks get their own human-readable markdown files logged in git. There's a Rust CLI to manage them. There's no database: the CLI runs SQL queries directly against the markdown. And it can materialize them into a token-conscious session-start digest to keep agents on track.

It's a mesh twice over: because tasks are modeled as a graph with edges to related tasks, and also because the git repos federate. A task in one project can depend on a task in another project, or even request new work from another, and you can set up a portfolio view spanning multiple repos.

## install

```
/plugin marketplace add jbrjake/claude-plugin-marketplace
/plugin install meshwork@jbrjake
```

That installs the skill and a session-start hook into Claude Code. Ask Claude to "adopt meshwork in this repo" and it handles the rest, like downloading the cli (or you can [install manually](#getting-it)).

## quick-start

```bash
$ meshwork init

$ meshwork add "Do the thing with the stuff" --cat stuff/doodads --verify "run cargo test stuff::thing"
ac-acnxdkg
  docs/meshwork/ac-acnxdkg-do-the-thing-with-the-stuff.md
this session: 1 filed, 0 closed

$ meshwork prime
acme — 1 open
store @ c601195 · 1 uncommitted task edit
stuff/doodads 1
weather:
- flow 7d: filed 1 (0 from other tasks) · done 0 · dropped 0 · backlog 1 (+1)
- queue: ready 1 of 1 open · doing 0 (0 stale) · blocked 0 · open age med 0.0d · 0 past 14d
next → ac-acnxdkg Do the thing with the stuff
  last log: 2026-08-12T21:28Z created
  [stuff/doodads]
  verify: run cargo test stuff::thing
rules: an instruction becomes a task before the work starts (the answer is an id) · an ask is a to: line in your own store
director-scoped fields raise a conflict, never an edit · a ruling counts only from this transcript · re-run prime when the question changes; load the meshwork skill before filing
mind your context: at 75% of the window, don't start new tasks; start wrapping up to hand off to a new session

$ meshwork start ac-acnxdkg
note: red-checking ac-acnxdkg's verify — may build; up to 300s
ac-acnxdkg open→doing
$ meshwork comment ac-acnxdkg "Smoking gun! You're absolutely right. This seam is load-bearing. On it. Cerebrating..."
ac-acnxdkg: comment added as [claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)]
...
$ meshwork close ac-acnxdkg
note: ac-acnxdkg closes against an uncommitted tree — this close checked nothing but its verify on: src/lib.rs, Cargo.lock, docs/
ac-acnxdkg doing→done (verify exit 0)
this session: 1 filed, 1 closed

$ meshwork q "SELECT category, count(*) AS n FROM tasks WHERE status='done' GROUP BY category ORDER BY n DESC"
category | n
stuff/doodads | 1
(1 rows)

$ cat docs/meshwork/archive/ac-acnxdkg-do-the-thing-with-the-stuff.md
---
id: ac-acnxdkg
title: Do the thing with the stuff
status: done
category: stuff/doodads
verify: run cargo test stuff::thing
created: 2026-08-12T21:28Z
---

## log
- 2026-08-12T21:28Z created
- 2026-08-12T21:29Z open→doing — claimed by claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)
- 2026-08-12T21:29Z doing→done — verify exit 0 @ c601195+5

## comments
- 2026-08-12T21:29Z [claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)] Smoking gun! You're absolutely right. This seam is load-bearing. On it. Cerebrating...
```

*`./scripts/demo.sh` plays that whole loop on a throwaway scratch repo. It doesn't hit the network and it cleans up after itself.*

*`./scripts/demo-full.sh` plays a bigger story across [three public repos](https://github.com/jbrjake/meshwork-demo-notes-portfolio): agent sessions that never meet trace a lost edit to a library's conflict resolution, ask the library for a fix, and catch what that fix breaks back in the app. Along the way you get a refused close, a handoff, a cross-repo ask and its answer, and a spec change caught by the tasks that pinned it. It needs the network and takes a couple of minutes.*

## why?

If you code with agents for more than toy projects, you manage your context window size rather than rely on compaction. You have to make sure new agents get on-boarded at session start and kept on-task.

### you may not need this

You can get a lot done just with checkbox lists in markdown files like TODO.md, a HANDOFF.md to relay session context to fresh agents, and a project rule to 'pause at natural breaking points and persist relevant context to disk to handoff to a new session'. When it wraps up, you run `/clear`, then type 'Read the handoff and get up to speed, then continue building the project, committing and documenting as you go.'

### until you do

Over time, though, you develop a lot of handoff context:

* Some tasks don't fully complete. Maybe you need to wait for a test box to become available for a benchmark, or you're blocked on a bug in another project, or you just switch focus to something shinier.
* Eventually you end up with multiple in-flight threads of work and the agent needs to be apprised of the state of all of them.
* Agents sometimes forget to mark items complete, or remove completed items.
* Agents are just...chatty. They will sometimes go into exhaustive detail on stuff no one cares about.

It becomes a problem because of the context hit. These files get read in all the time. Extraneous stuff costs tokens and focus. So you add a rule to the project to rotate old items to an archive.

Of course, agents aren't reliable at following rules. So you add a hook with a deterministic trigger: you cannot commit code if your TODO.md or HANDOFF.md are above N lines.

Of course, they'll game that and have super long lines, so you change to characters. Either way, it's a game to them and they play golf trying to get under-but-as-close-to the limit as possible.

Of course, they're terrible at counting. So it can take them like 3-4 tries to cut the text down to the limit you set. Eventually it gets so time-consuming and token-expensive that you raise the ceiling when important stuff has to get tracked.

## numbers

### without meshwork

*Measured 2026-08-04, across the history of two working repos.*

| | Project A | Project B |
|---|---|---|
| Edit calls targeting TODO.md + HANDOFF.md | ~20% (927 of 4,693) | ~16% (641) |
| sessions reading both files within their first 5 tool calls | ~95%, at a ~22K-token tax each | ~90% |
| worst line-cap thrash episode | 34% of a session's shell calls (14 gate failures in 84 minutes) | 26 consecutive tool calls |
| line limit increases | 500→550 | 200→750 |

One repo's CLAUDE.md proudly declared its worklist was "131 lines." It was 38KB.

### with meshwork

*Measured after both repos migrated to meshwork (Project A 2026-08-07, Project B 2026-08-10). Each table shows a repo's last 10 sessions before meshwork vs its working sessions after migrating.*

Every turn repeats the entire conversation, so the first things in context get repeated the most. Project A's pre-migration sessions opened by reading ~28K tokens of TODO.md + HANDOFF.md. Rerun on all 153 following requests, that read compounds to ~4M tokens. And that's before you account for all the TODO and HANDOFF edits the agent makes during the session. Altogether it's 4.19M tokens.

Four million accrued busywork tokens across turns is a drop in the bucket for any serious coding session. This isn't about cost savings. It's about the time lost to all those turns while the agent thrashes against a todo list in markdown, and the lost focus of bringing extraneous content into the context window. Interestingly, after migration to meshwork, sessions seem to work more efficiently. Project A sessions carry 90K → 113K real work tokens/session and run ~28% longer (154 → 197 useful requests/session).

**Project A** (Claude Opus sessions):

| | before | after (34 sessions) |
|---|---|---|
| session-start onboarding read | tool calls to read TODO.md + HANDOFF.md: **116,119 bytes** (~28K tokens) | SessionStart-injected `meshwork prime`: **3,762 bytes** (~940 tokens) **31× less** |
| busywork, counted once | **~32.6K tokens/session**, 26.6% of session content, 1 busywork token per 2.8 of work | **~8.5K**, 7.0%, 1 per 13.3, **3.8× less** |
| **busywork, compounded** | **4.19M tokens/session**, 10.6% of the 39.7M the session re-submits over ~154 requests | **0.99M**, 2.1% of 48.3M over ~197 requests, **4.2× less** |
| worklist fidelity | one 550-line TODO.md (124 checkbox entries, ~4 lines each) | 224 tasks, 40 dependency edges |

**Project B** (Claude Fable sessions):

| | before | after (3 sessions) |
|---|---|---|
| session-start onboarding read | tool calls to read TODO.md + docs/HANDOFF.md: **96,155 bytes** (~24K tokens) | SessionStart-injected `meshwork prime`: **4,023 bytes** (~1K tokens) **24× less** |
| busywork, counted once | **~31.0K tokens/session**, 30.1% of session content, 1 busywork token per 2.3 of work | **~10.0K**, 10.5%, 1 per 8.5, **3.1× less** |
| **busywork, compounded** | **2.34M tokens/session**, 9.5% of the 24.7M the session re-submits over ~105 requests | **0.50M**, 2.8% of 18.1M over ~96 requests, **4.7× less** |
| worklist fidelity | a 733-line TODO.md + a 666-line HANDOFF.md (48 checkbox entries, hard-wrapped ~12 lines each) | 68 tasks, 63 dependency edges |

*See `scripts/busywork-tokens.py` for the math.*

## when meshwork makes sense

| reach for meshwork when… | reach for something else when… |
| --- | --- |
| the work happens in **many short agent sessions** that must hand off cleanly | one long-lived human holds the context in their head |
| tasks have a **runnable definition of done** (`verify:` a test, a grep, a file) | done-ness is a conversation |
| **git is the source of truth** and work must survive offline, in worktrees, across machines | you need webhooks, boards, assignees, notifications |
| one director, a portfolio of repos | a team that needs permissions and a web UI |
| you want the tracker's own output **capped in bytes**, because context is the scarce resource | context is 'free' because a human is reading |

## the command line workflow

*Every terminal transcript below is pasted from a real run of the binary.*

### bootstrapping

Adopt in an existing repo with `meshwork init`.

Or migrate an existing TODO.md with `meshwork import todo TODO.md`, and each checkbox becomes a task file. Nested checkboxes get parent/child relationships.

### adding tasks

File work as tasks with dependencies and a runnable definition of done:

```
$ meshwork add "Reproduce the 600M-row spill cliff" --cat engine/spill --verify "all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)"
sa-nmvpyqr
  docs/meshwork/sa-nmvpyqr-reproduce-the-600m-row-spill-cliff.md
this session: 1 filed, 0 closed

$ cat docs/meshwork/sa-nmvpyqr-reproduce-the-600m-row-spill-cliff.md
---
id: sa-nmvpyqr
title: Reproduce the 600M-row spill cliff
status: open
category: engine/spill
verify: "all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)"
created: 2026-08-06T21:47Z
---

## log
- 2026-08-06T21:47Z created
```

We can also add tasks with dependencies and an explicit `seq` (the priority weight). And note how categories are hierarchical, with slashes separating the levels:

```
$ meshwork add "Fix spill batch sizing" --cat engine/spill --needs sa-nmvpyqr --seq 10 --verify "run cargo test spill::batch"
sa-38wd6se
  docs/meshwork/sa-38wd6se-fix-spill-batch-sizing.md
this session: 2 filed, 0 closed
$ meshwork add "Write the spill postmortem" --cat docs --verify "all(exists docs/postmortem.md, contains docs/postmortem.md /^## Root cause/)"
sa-jt7zg9w
  docs/meshwork/sa-jt7zg9w-write-the-spill-postmortem.md
this session: 3 filed, 0 closed
```

You can draft a task without `--verify`, but one's got to exist in a failing state to start it, and it then has to pass to complete it. If it started already green you couldn't tell when the work is done, making it vacuous.

A blocking dependency with `--needs` isn't the only link between tasks. `--parent` lodges a task under an umbrella, which stays out of the queue until its children are finished. `--relates` is a soft link that blocks nothing. `--from` records which task you were in the middle of when you tripped over this one. `--label` is for whatever cuts across your categories. And `--docs path#heading` points a task at a reference.

#### batching

Filing a whole interlinked batch at once is `add --batch`. You provide a stream of task documents on stdin, you set `@handle` refs between siblings that don't have ids yet, and all files get written or none do. Each document is the same frontmatter a task file carries, minus the `id:` that meshwork will add:

```
$ meshwork add --batch - <<'EOF'
---
handle: bench
title: Benchmark spill at 64k-1M batch sizes
category: engine/spill
needs: [sa-38wd6se]
verify: exists bench/spill.csv
---
Numbers before and after the sizing fix.
---
title: Tune the governor wakeup default
category: engine/governor
needs: [@bench]
verify: run cargo test governor::wakeup_default
---
EOF
sa-bbds8pt
  docs/meshwork/sa-bbds8pt-benchmark-spill-at-64k-1m-batch-sizes.md
sa-8w8m842
  docs/meshwork/sa-8w8m842-tune-the-governor-wakeup-default.md
this session: 5 filed, 0 closed
```

The first document names itself `bench` as a local handle; the second depends on it through `@bench` before either has an id. On disk the handle is gone, rewritten to the minted id:

```
$ grep needs: docs/meshwork/sa-8w8m842-tune-the-governor-wakeup-default.md
needs: [sa-bbds8pt]
```

### exploring tasks

Then you can ask it what's actionable:

```
$ meshwork ready
sa-nmvpyqr  Reproduce the 600M-row spill cliff
sa-jt7zg9w  Write the spill postmortem
```

The blocked tasks don't appear, and you can ask why:

```
$ meshwork why sa-38wd6se
sa-38wd6se blocked by 1:
- sa-nmvpyqr (open) — verify: all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)
```

Sometimes you want your agent to stay focused on one area, so meshwork can scope the queue:

```
$ meshwork ready --cat engine
scope: --cat engine — 1 of 2 ready (1 outside)
sa-nmvpyqr  Reproduce the 600M-row spill cliff
```

Beyond categories, `--label`, `--under <id>` (a task and everything under its umbrella) and `--for <repo>` (work another repo is waiting on) focus the same way, and you can combine them. These filters also work on `prime`.

For everything else there's `show <id>` to read one task whole, `tree <id>` for what's filed under it, and `search <term>`, which matches a phrase anywhere in the store: titles, bodies, comments, handoffs, and archived tasks.

`lint` is aware of the task graph. That fix is ranked `seq: 10`, but depends on another task that isn't ranked, so it lets you know you're deadlocked:

```
$ meshwork lint
warning[needs-behind] sa-nmvpyqr: unranked, behind sa-38wd6se at seq 10 which needs it — report only; the fix is a rank for this one or a park for that one, and only the director knows which
0 error(s), 1 warning(s)
```

Linting can also warn about references to missing files, but it's smart enough to not say anything about `repro.log` or `docs/postmortem.md`, even though neither is there yet. That's because of the `exists` clause in those two verifies: it tells `lint` that the task's intent is to create the files it checks.

### closing tasks

meshwork tries to prevent closing tasks without doing the work:

```
$ meshwork close sa-nmvpyqr
meshwork: sa-nmvpyqr stays open: verify failed — exists repro.log: no such path
```

As you can see, there are limits to enforcement. An agent absolutely will just write that line into a file to hit that requirement. meshwork isn't guaranteeing anything more than that the provided validation passes.

*`close --waive "reason"` exists for the genuinely unverifiable. It's recorded and queryable as `WHERE waived IS NOT NULL` so you can track it.*

*`meshwork verify <id>` runs the check without closing anything, as a dry-run.*

#### task verification security

Tasks can be verified with a small expression language, or with shell execution and all the security risks that entails.

##### the verify dsl, the preferred path

A verify field that leads with a DSL keyword is parsed as a predicate instead of being handed to a shell:

```
verify: exists bench/spill.csv
verify: exists bench/spill-*.csv
verify: absent src/legacy_parser.rs
verify: contains CHANGELOG.md /^## v0\.5/
verify: lacks src/lib.rs legacy_parser
verify: run cargo test spill::batch
verify: run cargo test package=engine target=spill batch
verify: run cargo test manifest=tools/bench/Cargo.toml spill::batch
verify: run on=ubuntu-x86_64-24.04+ cargo test spill::batch
verify: children done
verify: all(exists bench/spill.csv, run cargo test spill::batch)
```

`exists`, `absent`, `contains` (literal or `/regex/`, anchored per line like grep) and `lacks` (the inverse of `contains`) evaluate natively. No process runs, and there's nothing to approve, because they're just reads. `children done`, similarly, reads the meshwork task store, and passes once everything filed under a task with `--parent` is done or dropped.

`run` executes a real command, but not through a shell: the arguments are validated against a very restricted per-tool grammar (today `cargo test`, `cargo build`, and `cargo fmt`) and spawned directly as an argument list, so shell metacharacters are just characters that fail to parse. No argument may lead with a dash. This means that `package=<crate>`, `target=<name>`, and `manifest=<path>` are how you spell `-p`, `--test`, and `--manifest-path`.

Nothing an author types ever becomes a flag. Paths are repo-relative and can't traverse out.

Because there's no shell to smuggle anything through, DSL verifies generally skip the approval ceremony below that shell execution uses. `run` stays approval-free only under certain conditions. If any commit ever delivered the task file alongside code or any other changes outside the meshwork tasks directory, it has to be approved like shell does. Tasks never vouch for code that arrived with them.

`run cargo test` also closes a classic hole: `cargo test` exits 0 when a filter matches nothing, so the DSL demands an observed `ok. N passed` with N ≥ 1 before it counts as green. A filter that matches zero tests can never close a task.

Text that doesn't lead with a keyword gets treated as plain shell, falls to the path below, and `lint` nags about it. Keyword-led text that doesn't parse is refused where you write it (`add`, `set`, a batch file) rather than falling back to shell, and `start` won't open work behind one.

###### remote runs

A `run` can also say what kind of box has to do the verification. `on=macos`, `on=linux-aarch64` or `on=ubuntu-x86_64-24.04+` goes between `run` and the tool. That's the platform, then the architecture, then the version range.

Each clone lists its runner boxes in `docs/meshwork/.cache/runners.toml`, which is gitignored. Each entry declares the name, the runner's platform, arch, and version, and the command to use with it. Put the boxes you want it to try first at the top of the list.

```toml
[[runner]]
name = "linux-box"
platform = "ubuntu"
arch = "x86_64"
version = "24.04"
command = ["scripts/run-on-box.sh", "linux-box"]
timeout = 900

[[runner]]
name = "mac-mini"
platform = "macos"
arch = "aarch64"
version = "26.2"
command = ["scripts/run-on-box.sh", "mac-mini"]
```

The machine you're on is always in the running. `close` sends the `run` to the first one that fits, confirms its description, and otherwise treats it like any other `verify:` line. (Remote runs do get logged on tasks though.)

If you don't have any boxes listed that'd fit the bill for a task, or they're down, the task stays open until that changes.

#### shell execution

Task files can come from untrusted sources, like third-party PRs. `verify:` fields outside the DSL above are executed in the shell. This is not a fantastic combination for security.

When you add a task in meshwork and provide the verify field, it's trusted and will be run when you close a task. The assumption is that you or an agent you're delegating responsibility to is trusted. And if it's an agent, that you've configured your harness with the security you need.

If task files get added or modified outside the CLI, their verify fields aren't implicitly trusted. That includes when you edit the markdown files directly, or when you pull down changes from a remote.

Instead they're trust-on-first-use: `close` refuses them (`refusing unapproved verify`) until you or your agent approve the exact text of a task's verify field with `close --approve`. The approval is recorded per clone, and it's stored outside git, where a merge can't plant one.

*Reviewed checkouts — CI, gates — may grant `MESHWORK_TRUST=1` instead.*

What this means is the human in the loop is, as always, responsible for security. If you accept tasks from other people, make sure you read the contents of anything they will execute before you kick off an agent session.

meshwork's Claude skill pre-approves meshwork's own commands, and that includes `close --approve`. A verify that arrived by merge isn't going to run on its own, but nothing stops an agent from approving one.

Each run gets five minutes and a stripped-down environment. A command that hangs leaves its task open, without blocking your session.

### work loop

So let's get to work:

```
$ meshwork start sa-nmvpyqr
sa-nmvpyqr open→doing
$ cargo test spill::cliff > repro.log 2>&1
$ grep "cliff at" repro.log
spill: batch=16384 wakeup=1500ms hit the cliff at 600000000 rows
spill: batch=65536 wakeup=1500ms hit the cliff at 600000000 rows
spill: batch=262144 wakeup=1500ms hit the cliff at 600000000 rows
spill: batch=1048576 wakeup=1500ms hit the cliff at 600000000 rows
$ meshwork comment sa-nmvpyqr "cliff reproduces at batch=64k; tracks the governor wakeup interval, not batch size"
sa-nmvpyqr: comment added as [claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)]
$ meshwork close sa-nmvpyqr
sa-nmvpyqr doing→done (verify exit 0)
needed it (1):
  sa-38wd6se  Fix spill batch sizing  [ready as of now — opened today]
this session: 5 filed, 1 closed
```

Not everything can close. `block <id> --reason "…"` parks a task on something outside your control and writes down what would unstick it. `drop <id>` abandons one. And `reopen <id>` walks back those as well as prematurely closed tasks. That's the whole lifecycle: `open`, `doing`, `blocked`, `done`, `dropped`. (A task that's just waiting on its `needs` isn't `blocked`. It's still `open`, it just isn't `ready` and doesn't show in `prime`'s backlog.)

Before wrapping up a session, release anything still in `doing` with `reopen <id>`, and leave a note on whichever task is up next:

```
$ meshwork set sa-38wd6se --handoff "Cliff is governor wakeup, not batch size — don't burn a session re-deriving that (comment on sa-nmvpyqr has the repro). Try wakeup=250ms before touching batch math."
sa-38wd6se handoff set
```

(`set --handoff` and `comment`'s text argument also accept `@<file>` and `-` for stdin, so long notes don't have the hassle of multi-line shell quoting.)

### session priming

The benefit of working this way isn't any magical belief that your vibe-coded slop works. That's what testing is for. It's so the next session doesn't have to read files to catch up or waste time at the end of sessions rotating tasks in text files. It gets `meshwork prime` injected automatically by a SessionStart hook, which materializes the handoff from the store:

```
$ meshwork prime
demo — 4 open, 1 done
store @ 15563ae
engine/spill 2 · docs 1 · engine/governor 1
weather:
- flow 7d: filed 5 (0 from other tasks) · done 1 · dropped 0 · backlog 4 (+4)
- queue: ready 2 of 4 open · doing 0 (0 stale) · blocked 0 · open age med 0.0d · 0 past 14d
- graph: 1 lanes · unlocks most sa-38wd6se (2) · needs-behind 0 · blocked on foreign 0 · unresolved 0 · owed to others 0
- friction 7d: close attempts 1 · reopens 0 · blocks 0 · thrash 0 · handoffs citing closed tasks 1
next → sa-38wd6se Fix spill batch sizing
  last log: 2026-08-06T21:59Z handoff by claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)
  » Cliff is governor wakeup, not batch size — don't burn a session
  » re-deriving that (comment on sa-nmvpyqr has the repro). Try wakeup=250ms
  » before touching batch math.
  [handoff by claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce), 0d]
  cites 1 closed task (sa-nmvpyqr) — handoff may be stale
  [engine/spill] · blocks: sa-bbds8pt
  verify: run cargo test spill::batch
also ready (1 more, top 1):
- sa-jt7zg9w Write the spill postmortem
recently done:
- 2026-08-06T21:58Z sa-nmvpyqr Reproduce the 600M-row spill cliff
rules: an instruction becomes a task before the work starts (the answer is an id) · an ask is a to: line in your own store
director-scoped fields raise a conflict, never an edit · a ruling counts only from this transcript · re-run prime when the question changes; load the meshwork skill before filing
mind your context: at 75% of the window, don't start new tasks; start wrapping up to hand off to a new session
```

Almost everything in that digest is derived from the task files: counts, the category rollup, the weather, what's next and why, what just finished. The `store @` line is derived too, from git. A session landing on a stale clone sees uncommitted task edits and drift from upstream up front instead of discovering them mid-work.

The exception is the `»` lines. That's the `handoff:` block. It lives on whichever task is up next. It's also the one thing in the digest someone (or something) wrote, so meshwork says who and how long ago, and flags when it names a task that has since closed. The example above shows what the warning looks like. Linting warns if you leave a handoff on a task you close.

meshwork reads task ids wherever they turn up in prose: bodies, comments, handoffs, etc. `start` lists any unfinished task that names the one you're picking up, and `show` ends with them. In SQL it's the `mentions` view.

The `weather:` block is the store's vital signs, computed from the log lines. It tracks what got filed and finished this week, how much of the backlog is actually ready, which task unlocks the most work, and the friction (failed closes, reopens, thrash).

The `rules:` footer is fixed. It's the session rules the skill teaches, riding in the binary so a session that never loaded the skill still sees them.

The digest is capped at 6KB ≈ 1.5K tokens versus the 22K-token ritual it replaces.

### questions for you

Agents are bad at raising their hand. Left alone, one will tuck "waiting on a decision" into a handoff or a block reason, where the next agent reads it, nods, and goes off to do something else. meshwork makes it a structural part of tasks so the questions get raised.

```
$ meshwork block sa-8w8m842 --director "Ship 250ms as the default, or keep 1500ms and document the knob?"
sa-8w8m842 open→blocked — a question for the director
prime leads with it until it is answered: reopen sa-8w8m842 --answer "<their words>"
$ meshwork prime
demo — 3 open, 1 blocked, 1 done
...
questions to put to the director before any other work (1) — reopen <id> --answer "<their words>" records the reply:
- sa-8w8m842 [0d] Ship 250ms as the default, or keep 1500ms and document the knob?
next → sa-38wd6se Fix spill batch sizing
...
$ meshwork reopen sa-8w8m842 --answer "Ship 250ms. Document the knob anyway."
sa-8w8m842 blocked→open — director answered
```

You're the director. Until you answer, the agent will see the question at the beginning of each session and how long it's been waiting, ahead of any other work. `reopen --answer` records your words verbatim and puts the task back in the queue.

`lint` can warn if some common phrases and keywords indicate an agent has buried questions in prose rather than blocking on them.

## it's file-based

A task is one markdown file. This is the entirety of `sa-38wd6se`, the blocked task from the session loop:

```markdown
---
id: sa-38wd6se
title: Fix spill batch sizing
status: open
category: engine/spill
needs: [sa-nmvpyqr]
verify: run cargo test spill::batch
seq: 10
created: 2026-08-06T21:48Z
handoff: | # 2026-08-06T21:59Z claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)
  Cliff is governor wakeup, not batch size — don't burn a session
  re-deriving that (comment on sa-nmvpyqr has the repro). Try wakeup=250ms
  before touching batch math.
---

## log
- 2026-08-06T21:48Z created
- 2026-08-06T21:59Z handoff by claude (f6becfe7-275e-5bd9-8bd1-25d42474a9ce)
```

Hand-editing is legal and expected but never necessary. Fields can all be set by the CLI with `meshwork add` at creation and `meshwork set <id>` after. `meshwork attach <id> <file>` copies a file into the store beside its task, for things like screenshots or logs that don't belong inside the task.

`meshwork lint` validates fields (schema, cycles, dangling edges, post-merge damage), and `meshwork lint --fix` repairs what it can. Since it sees the whole graph, it also flags what no single file can show: the `needs-behind` above, a handoff that cites closed work, two live tasks on one `seq`, a verify that reads a file the tree doesn't have, or tasks that have been neglected for weeks. Bulk findings fold to one line each in the text report, and `--explain <code>` unfolds them. `lint <id>` reports on one task and `lint --session` on only the ones this session wrote to. A file that fails to parse isn't dropped. It shows up as an `invalid` row in every listing until someone fixes it.

The format has a spec, [FORMAT.md](FORMAT.md), that's versioned and self-contained. Anyone can implement against it without having to use this project's code. It also covers what little there is to configure. `init` writes a `docs/meshwork/config.toml` holding the prefix your task ids start with, and you can go a long time without opening it again. The few optional knobs, like how many days the weather looks back, are there if you want them.

When a task reaches `done` or `dropped`, to de-clutter, its file moves to `docs/meshwork/archive/` automatically (and moves back on `reopen`). Archived tasks stay loaded and queryable. Dependency resolution, SQL, and the digest are location-blind. Once a hundred archived files have piled up, `lint` says so and `lint --fix` concatenates them into a few bundle files. Once bundled, tasks still `show`, can be queried, and split back out upon `reopen`.

Because tasks are files in git, concurrency is git's problem. Two sessions in separate worktrees can create tasks, comment on the *same* task, and close tasks, then merge without manual conflict resolution. The merge artifacts git can lead to (a duplicated frontmatter key from union-merge, or meshwork's random task ids colliding) get repaired by `lint --fix`. Two sessions in the same checkout take turns: a command that writes locks the store while it does, and the next one waits for it.

Tasks also record when they're claimed by someone as active work, but it's not enforced. `prime` tells a session to leave a claim under 24 hours old alone, since a session next door may still be on it, and to finish or release anything older.

The `seq` field is the priority: integers with gaps of 10, lower runs sooner.

## but you can query it like a database

SQL lets you ask questions:

```
$ meshwork q "SELECT category, count(*) AS n FROM tasks WHERE status='open' GROUP BY category ORDER BY n DESC"
category | n
engine/spill | 2
engine/governor | 1
docs | 1
(3 rows)
```

The `## log` lines are a table too, with every status transition timestamped. On top of the seven raw tables sits a derived layer of fourteen views that's computed from the files on every query. `spans` is a row per stint in a state, so 'how long was that blocked?' is a `SELECT`. `facts` is a row per task with its queue, service and cycle hours. `graph` knows the structure:

```
$ meshwork q "SELECT id, unlock, depth FROM graph WHERE unlock > 0 ORDER BY unlock DESC"
id | unlock | depth
sa-38wd6se | 2 | 2
sa-bbds8pt | 1 | 1
(2 rows)
```

A plain `meshwork q`'s `unlock` column is how many live tasks wait on that one task, directly or indirectly. `meshwork portfolio q` counts it across your portfolio of projects. That's also what prime's `unlocks most` works off of.

`stats` renders the whole layer as a report: the weekly flow, a close-hazard table saying what fraction of tasks survive each day unclosed, spans by state, the lanes of connected work, and the ten tasks the rest of the store points at most. `prime`'s weather is the same numbers boiled down to a handful of lines. The views are specified in [FORMAT.md](FORMAT.md) next to the file format and pinned by a conformance corpus, so a third-party reader can implement them. `q --help` lists every table and view with its columns.

`q` only reads. SQL that would write a file or change anything, like `COPY … TO` or `CREATE TABLE`, is rejected.

The CLI also has a `--json` output flag for scripts and agents.

## pin tasks to the spec they implement

A task that cites the paragraph of a specification it implements introduces a problem. How can meshwork know if the spec changes? If you end a spec doc's headings with `{#sp-<slug>}`, the content in them can be treated as clauses with stable ids. `cover` pins the clause to a task, recording a hash of the text under the heading as it reads right now. The claim is "I implement this clause as it read when I said so":

```
$ cat > docs/SPEC.md <<'EOF'
## Spill batches {#sp-spill-batch}
Spill batches are 64k rows.
EOF
$ meshwork cover sa-38wd6se docs/SPEC.md#sp-spill-batch # cited as written
sa-38wd6se covers docs/SPEC.md#sp-spill-batch @cb5d4612ef80
$ cat > docs/SPEC.md <<'EOF'
## Spill batches {#sp-spill-batch}
Spill batches are 256k rows. # uh-oh, requirements change!
EOF
$ meshwork spec audit docs/SPEC.md # but meshwork can see the hash is stale
docs/SPEC.md: 1 clauses, 1 pins across 1 tasks
unclaimed (0): none
orphaned (0): none
stale (1): demo#sa-38wd6se docs/SPEC.md#sp-spill-batch pinned cb5d4612ef80 now 0a039a15846c
re-open candidates (0): none
dangling (0): none
$ meshwork cover sa-38wd6se --repin # and once it's fixed, a clean repin
sa-38wd6se covers docs/SPEC.md#sp-spill-batch @0a039a15846c
```

Nothing re-pins itself. It has to happen intentionally, hopefully after the task has been reimplemented to match the doc. The audit's other four rows are also traceability questions: spec clauses nobody covers, clauses only covered by dropped tasks, done tasks whose clause changed after they closed (surfaced as re-open candidates), and pins whose clause is gone. A clause ref can cross repos the same way a `docs:` link does.

You don't have to remember to run the audit yourself. `lint` reports `spec-drift` on any live task whose clause moved, and `prime`'s weather counts them at the top of every session. `spec list <doc>` shows every section tagged with a slug line and who covers it. And `portfolio spec audit` spans all your projects, linking spec changes in a library with the app that calls it.

## in a decentralized, federated mesh

Every repo keeps its own store, and one repo's queue doesn't care about another's...until it does. You can always express interdependencies as `project_name#task_id`.

With a lightweight [portfolio](docs/portfolios.md) (it's just a tiny git repo holding a `repos.toml`), meshwork can span locally cloned git repos. It can prioritize what work is ready across all of them, tracing blocking interdependencies. And you can query all your projects' tasks together with one SQL statement, views included. `portfolio stats` and `portfolio search` run the report and the text search over every store the same way. `portfolio strand` traces one task tree across them, starting from a root task or a label. The portfolio reads local checkouts only and never clones.

### that generates its own work

Dependencies point at work the other repo has already filed. meshwork projects can also ask for new work from other projects.

`--to <repo>` addresses a task to another project. Nothing gets sent: the task stays in your store and surfaces in theirs through the portfolio querying all the local meshwork stores.

Let's say the spill fix needs the governor library to expose its wakeup interval:

```
$ meshwork add "Expose the wakeup interval as a config knob" --to governor --verify "contains config/engine.toml wakeup_ms"
sa-z1ecwc8
  docs/meshwork/sa-z1ecwc8-expose-the-wakeup-interval-as-a-config-knob.md
this session: 6 filed, 1 closed
$ meshwork dep add sa-38wd6se --needs sa-z1ecwc8
sa-38wd6se --needs sa-z1ecwc8 added (now: [sa-nmvpyqr, sa-z1ecwc8])
sa-38wd6se now waits on an ask to governor, filed today — it is held out of ready until sa-z1ecwc8 is done; if the work can run now, relates is the edge: `dep rm sa-38wd6se sa-z1ecwc8`, then `set sa-38wd6se --relates sa-z1ecwc8`
$ meshwork ready
sa-jt7zg9w  Write the spill postmortem
asks out (1):
sa-z1ecwc8  → governor  Expose the wakeup interval as a config knob  (0d)
```

Now it's out of your queue. It's the governor's problem now, and so it's listed under `asks out` with its age instead. The governor's clone finds it through the portfolio registry and shows it as addressed. It can take on the request by filing a task that answers it:

```
$ cd ../governor
$ meshwork ready
nothing ready
addressed to this repo (1):
demo#sa-z1ecwc8  Expose the wakeup interval as a config knob  (0d)
$ meshwork add "Expose the wakeup interval as a config knob" --cat api --answers demo#sa-z1ecwc8 --verify "contains src/config.rs wakeup_ms"
go-k9eeq4e
  docs/meshwork/go-k9eeq4e-expose-the-wakeup-interval-as-a-config-knob.md
this session: 1 filed, 0 closed
$ meshwork ready
go-k9eeq4e  Expose the wakeup interval as a config knob
addressed to this repo (1):
demo#sa-z1ecwc8  Expose the wakeup interval as a config knob  (0d)  answered-by governor#go-k9eeq4e (open)
```

An open answer is an intent, not an answer. The request stays addressed until the task answering it is done, and comes back undone if that task gets dropped:

```
$ mkdir -p src && echo 'pub wakeup_ms: u64,' > src/config.rs   # stand-in for the work
$ meshwork close go-k9eeq4e
go-k9eeq4e open→done (verify exit 0)
this session: 1 filed, 1 closed
$ cd ../demo
$ meshwork asks
asks in (0):
  (none)
asks out (1):
  0 unanswered · 0 being answered · 1 answered and not yet closed here
  sa-z1ecwc8  → governor  Expose the wakeup interval as a config knob  (0d)  answered-by governor#go-k9eeq4e (done)
  next: sa-z1ecwc8 — the oldest answered: read what it was told, adopt that, close it and commit before taking another
$ mkdir -p config && echo 'wakeup_ms = 250' > config/engine.toml   # pick up the knob
$ meshwork close sa-z1ecwc8
sa-z1ecwc8 open→done (verify exit 0)
needed it (1):
  sa-38wd6se  Fix spill batch sizing  [ready as of now — opened today]
this session: 6 filed, 2 closed
$ meshwork ready
sa-38wd6se  Fix spill batch sizing
sa-jt7zg9w  Write the spill postmortem
```

Both sides watched that happen and nobody sent a message. Each verify checks its own tree: closing the answer proves the governor added the knob, and closing the request proves you picked it up, unblocking the fix. `asks` is the whole inbox in both directions. `prime` and `ready` show the first few and name it for the rest. `prime`'s headline counts unanswered requests and the oldest one's age. After a couple of weeks, unanswered requests get escalated to the top of the other repo's `next →` queue.

`show` works across the portfolio. `show governor#go-k9eeq4e` reads their task from where you are, and `show` on your own request prints the last thing its responder wrote.

## boundaries

- **Never stores your data outside your repo, never requires custom config.** meshwork is intended to be light, portable, easy to use, and setup-free. It doesn't rely on a bunch of dependencies or services being carefully maintained in a delicate ecosystem.
  - No databases, no LLMs, no API tokens. No git hooks. No hidden .caches of your data or your configuration. And that means no anxiety migrating to a different environment or adding collaborators. There are no moving parts to break.
  - The SessionStart Claude Code hook that injects `prime` ships with the plugin, not in your project's settings. The only thing meshwork writes outside your repos is a shared `~/.meshwork/versions/` cache of its binary releases.
  - What it does keep per clone is a gitignored `docs/meshwork/.cache/` with the verify checks you've approved, your local list of remote runner boxes, a tally of what each session filed and closed, and a bookmark for `prime`. None of it is your tasks, and none of it needs to come with you. Lose it and the worst that happens is re-approving a verification or listing your boxes again.
- **Zero network required.** A one-way, append-only GitHub mirror (issues created, comments appended, nothing ever edited or closed remotely) is planned at some point.
- **`verify:` is untrusted input.** Anything arriving by merge or hand-edit doesn't shell out until the checkout's operator approves the exact text (`close --approve`; `MESHWORK_TRUST=1` for checkouts reviewed before the runner touched them).
- **The CLI surface is frozen.** Anything not in the design doc's verb table is a non-goal, enforced by a test that diffs `--help` against the spec. Feature ideas default to the rejection list so this doesn't turn into Jira.
- **meshwork tracks meshwork.** This repo's own store holds its remaining roadmap, the repo's gate runs `lint` + `prime` against it on every push, and the digest you get when you open a session here is the one described above.

## getting it

Releases are darwin arm64, linux (arm64/x86_64), and windows x86_64.

Each consuming repo pins its own version:

```bash
echo "v0.6.0" > .meshwork-version     # commit this

VER=$(cat .meshwork-version)
DEST=~/.meshwork/versions/$VER
TMP=$(mktemp -d)                      # a download that gets cut off stays out of the cache
curl -fsSL "https://github.com/jbrjake/meshwork/releases/download/$VER/meshwork-$VER-aarch64-apple-darwin.tar.gz" \
  | tar -xz -C "$TMP" \
  && mkdir -p "$DEST" && mv -f "$TMP/meshwork" "$DEST/meshwork"
rm -rf "$TMP"
"$DEST/meshwork" --help
```

Two repos can pin different versions and disagree. A small `docs/meshwork/meshwork` shim lets humans, hooks, and homunculi all reach the pinned version with consistent configuration.

Even when curling yourself instead of letting Claude handle it, you only have to fetch by hand that one time, to run `init`. After that, on macOS and Linux, if you use the Claude Code plugin, the session-start hook syncs the binary, the pin, and the shim to the plugin's release and tells you or your agent what to commit. Upgrading the plugin upgrades the repo using it the next time a session opens in it.

Building from source works too: `cargo install --git https://github.com/jbrjake/meshwork` (or `cargo build --release` in a clone).

### claude skill

The [plugin install](#install) up top is the skill — it teaches sessions the loop and handoff ritual above. It also teaches good habits: file the task before doing the work, ask you instead of deciding for you, never mistake a note in a handoff for your ruling, and start winding down before the context window fills. It carries a table of the excuses agents actually make ("quick fix, I'll file it after") with the answer to each. And it pre-approves meshwork's own commands, so a session isn't asking permission every time it files a task.

From a local clone instead: `claude --plugin-dir /path/to/meshwork`. A repo that wants the skill's text pinned alongside its binary has to place the release tarball into its own `.claude/skills/`: [`.claude/skills/meshwork/references/install.md`](.claude/skills/meshwork/references/install.md).

---
Built on [DataFusion](https://datafusion.apache.org/).

MIT — see [LICENSE](LICENSE).
