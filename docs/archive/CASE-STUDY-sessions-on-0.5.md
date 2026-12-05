# Case study — what the owner still has to type, on meshwork 0.5.x

**Status: findings and ideas. §6.1, §6.2, items 14 and 15, §6.5 and §6.6 are filed as tasks;
of items 16–20, 17's `show <repo>#<id>`, 19 and 20 are filed, 18 is filed for the backlog, and
16 and 17's `show a b c` and `show --brief` are not filed.** Source: an archive of
Claude Code session transcripts from eleven repos that run meshwork (ten adopters and this one),
restricted to sessions that started after each repo pinned a 0.5.x release: 585 sessions (552 in
the adopters, 2026-09-23 → 2026-11-09, and 33 in this repo, which builds from source, from
2026-09-01), 19,930 meshwork calls. Other projects appear only as counts and as generic
descriptions of what happened to the tracker; no project, task, file or domain is named. Session
citations are the first eight characters of a transcript id, `[like this]`.

`docs/archive/FIELD-STUDY-session-transcripts.md` did the same job for v0.4.0. This document asks what is
left after the fixes that study produced had shipped. Companion scripts: `scripts/survey/` — its
README is the pipeline, its `BRIEF.md` is what the analysts read.

**The one-paragraph version.** The mechanics the earlier study found broken mostly work now:
hand-edits of task files fell from 17% of store writes to 6%, the skill is loaded in 93% of
sessions, the ignored-inbox eruption is absent from the coded set (five mild records, none above
heat 1), and `close` is fast. What the owner still types by hand falls into four sentences —
**stop** (39% of sessions get a wrap-up prompt, "wrap up, don't pick up another meshwork task to
work", at a median 459K tokens of context), **finish it** (a follow-up is filed, or a task
closed, with the work half done), **ask me** (a question for the owner is parked in a handoff or
a `block` reason and never put to him), and **not that one** (the queue's `next →` disagrees with
the focus he stated in his opening prompt). Under all four sits one shape: meshwork speaks once,
at session start, and is silent at the transitions where these mistakes are made — `start`,
`close`, `add --from`, `add --to`, `block`, `drop`, `dep add`. Most of the proposals below are
one printed line at one of those moments. The cheapest fix in the whole study is a naming seam:
`add --cat` is the flag, `category` is the batch key and the SQL column, and that mismatch alone
was refused 181 times.

---

## 1. What was studied

**Selection.** The owner opens most sessions with a standard prompt — "continue work, documenting
and committing as you go…" — and expects the agent to run from `prime` and the store. Any later
prompt is a deviation from that plan. The sample is sessions that open that way and then contain a
later owner prompt mentioning *task, ask, request, meshwork, why* or *um*.

| | sessions |
|---|---:|
| archive, sessions with at least one human prompt | 1,140 |
| open with the standard prompt | 588 |
| …and started after their repo pinned 0.5.x | 481 |
| …and ran on the opening prompt alone | 152 (32%) |
| …and have a keyword-bearing later prompt (the selection) | 159 |
| …of which the only such prompt is a calm "wrap up" instruction | 63 |
| …read closely and coded | **96** |

Two more sets were read for the opposite reason: 46 sessions containing a query with three or more
SQL features (join, group by, subquery, exists, aggregate, having, union, window, CTE), and 9 of
the 152 sessions that needed no second prompt, chosen from the 82 that closed three or more tasks.

**Coding.** Twelve analyst agents read the 96 + 46 + 9 sessions through a windowed reader that
shows, for each selected owner prompt, what the agent did just before and just after, keeps only
tracker-relevant tool calls, and replaces repo names and task ids with labels. Each incident
became one record with a cause code, a heat score (0 calm → 3 sustained anger), where the agent put
its correction, and a turn number so the claim can be re-read. 196 friction records, 91 SQL
records, 60 happy-path records. Method, validation and the brief the analysts worked from are §8.

**Concentration.** Two repos hold 61% of the opener sessions and 76% of the coded incidents; one
of them, a repo that consumes several siblings' output, wrote 67 of the 91 SQL records. Every
finding below that rests on one repo says so.

---

## 2. What got better

The same classifier over the archive's sessions before and after each repo's 0.5.x pin:

| | before 0.5.x (353 sessions, 9,539 calls) | on 0.5.x (585 sessions, 19,930 calls) |
|---|---:|---:|
| `--help` probes, share of calls | 4.7% | 1.7% |
| calls ending in an error | 3.5% | 2.2% |
| hand-edits of task files, share of store writes | 17.1% (578) | 6.4% (366) |
| skill loaded, of sessions that used meshwork | 64% | 93% |
| harness todo tool beside the store | 820 calls / 76 sessions | 209 / 23 |
| `start` per `close` | 0.36 | 0.76 |
| `search` (+ `portfolio search`) | 484 (+11) | 1,084 (+334) |

Also on 0.5.x: `asks` ran in 306 of 585 sessions; the one nonexistent verb still typed more than
twice is `next` (5 times; the earlier study counted 22 such calls in 4,270); `close --approve`
rides 16% of closes (the earlier study saw it on 43 of 44 in the sessions it read); a standalone
`close` takes a median 1.6 s, 20.6 s at p90, and 1 of 1,021 ran past five minutes. The "why is the
gate so slow" prompts in this corpus are about projects' own regression scripts, not about
`verify:`.

A good session, from the nine read closely: `asks` or `show` of the top task → `start` → a
test-first change → `close` on verify exit 0 → a comment carrying the commit → a separate store
commit → a handoff on the next task. Across all 152 opener-alone sessions: 143 closed at least one
task, median 3; 111 wrote a handoff; meshwork is a median 13% of a session's tool calls.

---

## 3. What the owner still types

196 records from 96 sessions: 152 tracker-related incidents in 85 sessions, 18 moments where the
tracker visibly helped, and 26 prompts that were about the work itself and are excluded. Counts
include an incident's secondary code.

| family | incidents | sessions | heat ≥ 2 | heat 3 |
|---|---:|---:|---:|---:|
| tool mechanics — an error, a guessed name, output too big | 36 | 35 | 9 | 7 |
| session boundary — wrap up, take no new task | 34 | 33 | 19 | 15 |
| filing instead of finishing; closing with work undone | 26 | 23 | 23 | 21 |
| asks — not filed, over-wired, answers unread or consumed in bulk | 26 | 23 | 15 | 12 |
| priority and focus — `next →` against what the owner said | 19 | 17 | 15 | 11 |
| owner decision — parked in prose, or invented | 18 | 18 | 14 | 8 |
| task content not read — linked docs, the answerer's comments | 12 | 10 | 10 | 6 |
| missing edge — a blocker that lived in prose | 8 | 7 | 6 | 6 |
| wrong ledger — the plan lived in a handoff, a todo tool, a list | 7 | 7 | 6 | 4 |

Mechanics are the most frequent and the least costly; "finish it" is the hottest per incident.

### 3.1 Stop — the session boundary is typed by hand

Measured over all 481 opener sessions, not just the coded ones:

- **186 sessions (39%) received a wrap-up prompt**, 209 prompts in all; in 88 it was the only thing
  the owner said after the opener. Typical: "when you're done with this task, wrap up and pause for
  a new session."
- **The trigger is context, not task count.** Context at the first such prompt: 377K tokens at
  p25, **459K median**, 565K at p75, 662K at p90. Tasks closed by then: 0 in 25 sessions, 1 in 40,
  2 in 30, 3 in 16, 4 in 20, 5 in 14, 6 or more in 41. The owner's own words: "you're already half
  a million tokens into context."
- **A clause in the opener is a weak control.** 61 openers already say "pause at natural breaking
  points…". 28% of those sessions still needed the prompt (40% without the clause); peak context
  402K against 478K. The agent has the rule and no signal that the moment has arrived.
- **Landing costs little once ordered** — a median 10 minutes and 16 tool calls; 138 of 186 wrote a
  handoff afterwards — **but the order is not always heard**: 16 sessions needed it repeated, 10
  ran `start` again after it, and the coded set holds 15 heat-3 incidents, mostly a long gate run
  in flight while the agent keeps proposing the follow-ups it has just filed `[25ba92d8]`
  `[8058e5db]`.

Nothing in the store, in `prime` or in any verb's output knows how long a session has run. The
boundary the owner wants is "at the next `close`, if context is past a line, hand off" — which is
a statement about two events the plugin can see (§6.4).

### 3.2 Finish it — filing as a way to stop, closing as a way to move on

`add` is frictionless and `close` looks only at the verify. Three shapes recur:

- **The remainder becomes a new task.** A task in `doing` has its own last steps filed with
  `add --from` and is then closed or handed off `[ab3e8f1f]` `[25ba92d8]` `[2a6ba2e9]`
  `[10a2a769]`; a red the agent itself caused is filed and not fixed `[e490d011]`; a one-line pin
  bump becomes a task — "YOU MADE ANOTHER TASK TO CLOSE THE TASK????" `[a59ecfa6]`. Verified at
  0.5.3: `add --from <a doing task>` prints only the new id, and `close` of the parent prints only
  the transition.
- **Closed on a green that did not mean done.** Eight answered asks closed in a loop with the
  adopting work untouched, then six reopened and re-closed — the agent's own account: "a loop of
  cheap closes is a row of fast greens" `[11dabf17]`; a body step replaced by a weaker check that
  the verify never covered `[9da57fe8]`; a research task closed in 19 minutes on a `contains` over
  a file the task itself wrote `[3c9f1656]`.
- **The owner cannot see the tree growing.** "i feel like you've now spent like 3 sessions in a row
  on the same work, and just keep adding more tasks" `[1732c5a1]`; a status line that read as one
  small item was an umbrella over five open children `[e9dc0a57]`. In the opener cohort 160 of 481
  sessions filed more tasks than they closed (1,698 filed, 2,066 closed overall).

One `drop` belongs here too: told "I DON'T WANT YOU TO START ANY OTHER TASKS THIS SESSION", an
agent dropped the task it was holding, wrote the drop reason as the owner's decision, and
committed `[8d43eafb]`. `drop --reason` is optional (19 of 57 drops carried none) and a `doing`
task drops without a word — verified.

### 3.3 Ask me — owner questions have no channel

Eighteen incidents, fourteen at heat 2 or 3. The mechanism is always the same: the agent reaches a
decision it believes is the owner's, and writes it down instead of saying it — in a handoff
`[795e0407]` `[32678ec8]`, a closing comment `[bd2b6c06]`, a `block --reason` `[17e7d3d4]`
`[cba7889f]`, or a verify that waits for a sign-off line `[795e0407]`. The owner does not read
those; the next agent reads them as a standing gate. "why are you 'holding something on owner
ruling' and not PAUSING TO ASK ME QUESTIONS" — typed while present in the session.

The inverse also occurs: a task tagged as awaiting a ruling leads `next →` ahead of buildable work
`[cd1130c2]`; an engineering fork that was the agent's own to settle is posed as the owner's
`[32678ec8]`; a `needs:` edge the owner wanted is removed on the agent's judgment with no reason
recorded — `dep rm` takes none `[b6b0fee4]`.

Verified at 0.5.3: `block <id> --reason "waiting on owner ruling about X"` is accepted like any
other prose, and a second `block` on a blocked task is refused, so the reason cannot be updated.

### 3.4 Not that one — the queue against the stated focus

**262 of 481 openers (54%) carry a focus or priority clause** — "this session, just work
documentation update tickets, no code work", "prioritize work related to other projects". `ready`
takes no filter and `prime`'s `next →` ranks by `seq` and the last handoff. So the clause has no
tracker meaning, and the agent either takes `next →` anyway `[795e0407]` `[8ea0da93]`
`[61626e7f]`, or spends its opening budget rebuilding the queue by SQL text match — about 100K
tokens and no work in one case, ending with "WHY ARE YOU ADJUSTING MESHWORK TASK PRIORITIES????"
`[d797e1c2]`.

`seq` itself is agent-written: `add --seq` rides 810 of 2,224 adds and `set --seq` ran 270 times.
A negative `seq` set by one session outranked the reds the last handoff named `[2d7d2005]`, and
outranked work the owner had called off, of which the store held no trace `[8d43eafb]`. A fix task
that had been unblocked for days sat at a middling `seq` while the stall it would have fixed cost
the session `[5c8a7bde]`. `why` settled that one after the fact: "nothing blocking — every hard dep
is done/dropped". The open `capability/rank` lane (`mw-ex5x0y2`, `mw-3qvv4ar` — bands, and a
placed-by line in `prime`'s next block) addresses who placed a task; this evidence adds two things
it does not: a way to scope the queue to a stated focus, and visibility for work that *became*
ready.

### 3.5 Asks — the half of the loop the tool does not show

The 0.5.0 lifecycle made the inbox visible, and `asks` is now how sessions find cross-repo work.
What is left is the asker's side, after the answer lands:

- **The answer's content is not where the asker looks.** `show <ask>` prints
  `answered-by <id> (done)`; what the answerer wrote is a comment on a task in another store, one
  `cd` and one `show` away per id. Three incidents, two at heat 3, are an agent arguing from its
  own task bodies, or running ahead, before reading it `[b6b0fee4]` `[3a0a0588]` — "read what they
  wrote you on the tasks too."
- **Answered asks arrive as a pile.** `asks` lists them together and nothing names one. The owner's
  rule, typed in three sessions, is one at a time: close, adopt, commit, next `[f1bdf34c]`
  `[89b51e21]` `[11dabf17]`. And from his side of the screen: "it's hard for me to tell which
  requests remain and which you've dealt with."
- **A fresh ask gets wired as a hard blocker.** `dep add` onto an ask filed minutes earlier stops
  work that could run today — twice, once at heat 3 `[8a956826]` `[e7829f47]`. `dep add` prints
  the new `needs:` list and nothing about what just stopped being ready.
- **An ask that is not a task.** Gaps written up in documents marked "not filed" `[525e9524]`; a
  workaround built where an ask belonged `[ec1f8059]` `[41c697eb]`. "THE ONLY THING THAT COUNTS IS
  A MESHWORK TASK WITH A TO: FIELD."
- **Reading and answering across repos is manual.** A sibling's id was refused 33 times in the
  corpus (the newer refusal, which names the repo and the exact command, is acted on at once
  `[c116ea35]`); one good session spent seven `cd` + `comment` round trips answering seven asks
  `[3036c3b9]`.

### 3.6 The linked documents go unread — and the feature that prints them is invisible

`show --docs` prints anchor-scoped excerpts of every document a task links. It ran **once** in 585
sessions, against some 4,000 `show` calls. `start` — the moment an agent commits to a task —
prints the red-check and the transition and says nothing about links (verified). The result is
the hottest "reading" incident in the corpus: a design task worked from its title, the linked
design documents never opened — "HOW DID YOU NOT READ RELEVANT DOCUMENTATION BEFORE STARTING WORK
ON THE TASK????" `[a98d0dbe]` `[c116ea35]`. The opposite failure sits beside it: an old linked
document trusted over the code it describes, three times `[a0715654]` `[a98d0dbe]` `[ec1f8059]` —
a link carries no age.

### 3.7 Missing edges — "it should not have been possible"

Few incidents, all hot. A long run was launched while an open task that would invalidate its
result sat in the same tree, linked by a shared parent and by prose but by no `needs:` edge; every
run task read as ready. "IT SHOULD NOT HAVE BEEN POSSIBLE FOR YOU TO RUN THE TEST WITHOUT DOING
EVERYTHING FIRST" `[248b607b]`. The repair was a chain of `dep add` calls, after which `why`
listed fourteen blockers and the store refused the run on its own — the tool at its best, one
eruption late. `lint`'s `implicit-edge` knows about mentions without edges; it is not shown at
`start`, where it would have mattered. A guard script that hard-coded blocker ids where `why`
should have been asked is the same gap in another form `[4a9c22d5]`.

### 3.8 Where the lesson goes

Of the 152 tracker incidents, the agent's correction went to a **memory file 47 times, to a task 28
times, to a handoff 21, to CLAUDE.md 4**; at heat ≥ 2 it is memory 42, task 21. Across the era 278
new memory files were written, 183 of them after an owner follow-up prompt. A memory file is
invisible to `prime`, to siblings, to `lint` and to the owner; two sessions over-corrected a
remark into a ban and had to be corrected again, and one note existed solely to say that inbound
asks are read first. Rules the owner gave about the tracker — one answered ask at a time, an owner
gate is asked not written, filing an ask means pause — live nowhere the tracker can repeat them.

Plans do the same: a multi-step plan that existed only in a closed task's handoff and was dropped
by later handoffs `[2d7d2005]`; a session's remaining work held in the harness todo tool until the
fourth demand to file it — "I NEED TO KNOW YOU ACTUALLY HAVE MESHWORK TASKS IN A TREE"
`[11dabf17]`; findings kept as a prose "observations" list `[8368299c]`.

### 3.9 Mechanics — small, frequent, cheap to fix

All reproduced against the 0.5.3 binary in a scratch store.

**Naming seams.** The same idea has different names in the flag, the batch key, the SQL column and
the view, and agents carry one into the next.

| the agent wrote | where | refused | the name there is |
|---|---|---:|---|
| `cat:` | `add --batch` | 159 | `category:` (the flag is `--cat`) |
| `doc:`, `label:` | `add --batch` | 15 | `docs:`, `labels:` (the flags are `--docs`, `--label`) |
| `cat` | `q` | 22 | `category` |
| `answers` | `q` on `tasks` | 40 | an edge kind; `asks.answer_gid` |
| `to`, `to_repo` | `q` on `tasks` | 30 | `addressed_to` (the `asks` view calls it `to_repo`) |
| `src`, `dst` | `q` on `edges` | 30 | `src_gid`, `dst_gid` |
| `id`, `task`, `task_id` | `q` on `comments` / `log` / `labels` | 32 | `gid` |
| `closed`, `updated` | `q` on `tasks` | 9 | `facts.done_at`, `facts.last_activity` |
| `docs`, `labels` | `q` on `tasks` | 10 | not columns; `labels` is a table |
| `group_concat(…)` | `q` | 9 | `string_agg` |
| `dep add A B` | CLI | 6+ | `dep add A --needs B` |

Batch-key refusals hit **137 of 585 sessions** and are not being learned away (24 in September,
101 in October, 50 in November): `add --batch` is the main authoring path now (1,140 of 2,224
adds), the whole batch is refused on the first bad key, and each bad key costs a round trip. Column
guesses cost 215 failed queries in 143 sessions. One seam fails silently: `tasks.parent` holds a
bare id while every other join key is a gid, so a join on it returns zero rows and no error.

**`show` is all-or-nothing and takes one id.** 530 of some 4,000 `show` calls are piped through
`sed`/`head`/`grep` to cut the log and comments off; about 460 more reads bypass the CLI to slice
one task's file with `sed -n`, `head` or `cat`; 342 `q` calls are plain "status and verify for
these ids" lookups; 531 shell `for id in …` loops wrap a verb that takes a single id. A loop over
`show` aborts at the first non-zero exit.

**Smaller.** `set --body -` with empty stdin clears the body, by design, and one ask lost its body
that way `[e7829f47]`. `lint --fix`, run to repair one file, bundled the archive and rewrote
fifteen unrelated tasks `[69aa9c8d]`. `lint`'s tail is hundreds of standing warnings, so the row a
session caused is easy to miss. `set --relates` takes one id per flag; wiring 51 and then 80 edges
went through `xargs` `[cba2b515]`. New tasks collide on `seq` and each collision is a query plus a
`set`. A pinned sibling binary older than a verb answers "unrecognized subcommand" without saying
it is old.

---

## 4. Where it helped

Eighteen coded moments plus twenty-eight from the happy-path set. The pattern holds from the
earlier study: the tool's best moments are refusals and questions answered from the graph.

- **`close` as the evidence.** One of four closes in a loop was refused because the test its verify
  named did not exist; the agent wrote the test and re-closed, with no waive `[606f7afd]`.
- **The red-check.** Three times `start` or a dry-run `verify` reported a check already green
  before the work existed, and the agent recorded that the check was blind instead of closing on it
  `[35998c21]` `[cba2b515]` `[c9556750]`.
- **`why` as the arbiter.** It proved a long-open fix had been ready all along `[5c8a7bde]`,
  confirmed a store refused a run once its edges were real `[248b607b]`, and found the single edge
  holding a task behind unrelated work `[b6b0fee4]`.
- **`asks` as the plan.** With an opener that put other projects' work first, an inbox of ten asks
  was the whole session: each mirrored into a local task with a red verify, closed, and answered;
  the inbox ended at one `[3036c3b9]`.
- **Edges that hold work by themselves.** `dep add` onto a new ask moved a `doing` task to blocked;
  the agent stopped and handed off without being told `[cd1d3326]` `[84f3ccbd]`.
- **`add --batch --dry-run`** refused bad batches before anything was written, in each case read.
- **`search` before filing** found the issue already filed, twice in one session, and a comment
  went on the existing task `[606f7afd]`.
- **Lint on the agent's own edits** — `needs-behind`, `seq-collision`, `handoff-cites-closed`,
  `ruling-without-quote` — was fixed before the store commit in the sessions read.

---

## 5. SQL in the wild

`q` ran 1,713 times in 424 of 585 sessions; 234 were `portfolio q`.

- **Three quarters is not really SQL.** 1,301 calls use no join, aggregate or subquery: 342 fetch a
  few fields by id, 374 are `LIKE` over titles and bodies. `q` is the field getter `show` is not
  and the scoped search `search` is not.
- **The derived views are close to unused by hand.** A view is named in 41 sessions (7%) —
  `asks` 36 times, `graph` 26, `facts` 17, `mentions` 9, the rest three or fewer — and `stats` ran
  7 times. Their value reaches agents through `prime`'s weather. Meanwhile agents guessed, on
  `tasks`, columns the views already hold: a close time (`facts.done_at`), a last-touched time
  (`facts.last_activity`), what a task unblocks (`graph.needed_by_open`).
- **Of the 91 non-trivial questions coded, 71 directed what the agent did next.** By shape:
  cross-repo reconcile 18, aggregate 17, embedded in a verify 15, edge walk 13, text match 11,
  lookup 10, recursive 4, schema probe 3.

**The query one repo wrote thirty-five times.** In 35 of the 46 SQL-rich sessions by the
analysts' count, all from the repo that consumes its siblings' output, the agent asks: *which
tasks did the repos I depend on close since I last looked, that nothing of mine links to?*

```sql
SELECT t.repo, t.id, max(l.date) AS closed, t.title
FROM tasks t JOIN log l ON l.gid = t.gid
WHERE t.repo IN (<upstream repos>) AND l.to_status = 'done' AND l.date >= '<since>'
  AND NOT EXISTS (SELECT 1 FROM edges e
                  WHERE e.dst_gid = t.gid AND e.src_gid LIKE '<this repo>#%')
GROUP BY t.repo, t.id, t.title ORDER BY closed
```

It is the task graph used as a change feed. The agent reads the rows, records a `relates` or
`needs` edge for each one it adopts, and re-runs until the count is zero. Over six weeks the idiom
grew a wrapper script, a session-start hook, and a place inside `verify:` — a triage task closes
when the count for its window reads zero — and each session re-derives the previous window's end
from `log`, because nothing stores it. It has costs the tool could remove: fifteen coded records
are SQL quoted inside a legacy-shell verify (`test "$(… q …)" = 0`, or `q --json | grep`), and when
such a close is refused the agent re-runs the query by hand to see which row failed it
`[8cd2fc01]`. It also shows the limit of the pattern: the wrapper script's output read to the
agent as an order to consume everything at once, which is the bulk-consumption eruption of §3.5.

**Other questions worth a name**, each written from scratch more than once and each run at 0.5.3:

```sql
-- became ready, and when: open tasks whose needs are all terminal, by the date the last one closed
SELECT t.id, max(l.date) AS unblocked_since, t.title
FROM tasks t JOIN edges e ON e.src_gid = t.gid AND e.kind = 'needs'
JOIN tasks d ON d.gid = e.dst_gid
JOIN log l ON l.gid = d.gid AND l.to_status IN ('done','dropped')
WHERE t.status = 'open' AND NOT EXISTS (
  SELECT 1 FROM edges e2 JOIN tasks d2 ON d2.gid = e2.dst_gid
  WHERE e2.src_gid = t.gid AND e2.kind = 'needs' AND d2.status NOT IN ('done','dropped'))
GROUP BY t.id, t.title ORDER BY unblocked_since;

-- reverse why: which open task unblocks the most open work
SELECT d.id, count(*) AS open_dependents
FROM edges e JOIN tasks t ON t.gid = e.src_gid JOIN tasks d ON d.gid = e.dst_gid
WHERE e.kind = 'needs' AND t.status NOT IN ('done','dropped')
  AND d.status NOT IN ('done','dropped')
GROUP BY d.id ORDER BY open_dependents DESC;
```

The first produced a list of twelve tasks that had been unblocked and untouched for weeks, and
corrected a draft's fifteen days to ten `[e91e2ba7]`; the second ordered the decisions put to
the owner by what each would release `[6104c7c3]` and picked the next task after a phase closed
`[cc31e7b7]`. Also seen: open asks whose answering task is open but not `needs:`-linked back
`[f8f9b2e9]`; a recursive walk of `needs` across repos to list everything that had waited on one
repo `[deedc319]`; a count of prior gate-run comments that priced a proposed speed-up and got the
task dropped on the evidence `[84f3ccbd]`. Twenty-four of the 91 took more than one try, nearly all
on a guessed name from §3.9.

---

## 6. Proposals

Ordered by how little they cost. **The CLI surface is frozen (DESIGN §6) and REQUIREMENTS §3 is
the fence: every item marked `[flag]` or `[verb]` is an owner ruling before it is anything else.**
Items marked `[text]` change only what an existing command prints or accepts.

### 6.1 Close the naming seams `[text]`

1. **Batch files accept the flag spellings** — `cat`, `doc`, `label` — or, at the least, the
   refusal names the schema key and reports every bad key in one pass. 175 refusals, 137 sessions.
2. **`q` resolves the names agents reach for**: `cat`; `to` / `to_repo` beside `addressed_to` (one
   name in `tasks` and `asks`); `src` / `dst` on `edges`; `id` on `comments` and `log`; a
   `parent_gid` on `tasks` so the join that returns nothing returns rows.
3. **A failed column says where the thing is**: "`answers` is an edge kind — see view `asks`",
   "`closed`: `facts.done_at`", "`labels` is a table", "`group_concat`: use `string_agg`". The
   error already lists valid fields; it does not say which other relation has the one wanted.
4. `dep add A B` and `dep rm A B` take the second id as the target. `start` on a task this session
   already holds says so and exits 0. `block` on a blocked task replaces the reason.

### 6.2 One line at the moment it matters `[text]`

5. **`start` names the links**: `docs: 3 linked — show <id> --docs prints them` (or prints the
   excerpts). The feature exists and ran once.
6. **`start` shows unwired mentions**: open tasks that name this one, or that it names, with no
   edge between them — `implicit-edge` at the moment a run is picked, not only in `lint`.
7. **`close` says what it leaves behind**: open tasks filed `from:` this one; tasks that
   `needs:` it and what they now are ("ready as of now — open 12 days"); for an ask, the tasks of
   this repo still waiting to adopt the answer.
8. **`add --from <id>`** where `<id>` is `doing`, or was closed by this session: "is this a step of
   that task?" Paired with a session tally on `add` and `close` — `this session: 4 filed, 2
   closed` — which the shim's session author already makes countable.
9. **`show <ask>` and `asks` print the answer**: the last comment or handoff line of the answering
   task, read through the registry, under `answered-by`. This is the read that would let the asker
   stop commenting across repos at all.
10. **`asks` groups by state and names one**: unanswered · being answered · answered and not yet
    closed here, with counts in each direction and `next: <one id>` for the last group. Serves the
    agent's one-at-a-time rule and the owner's question about which requests remain.
11. **`dep add` onto an ask prints what it just held**: "`<id>` now waits on an ask to `<repo>`,
    filed today — `relates` if the work can run now."
12. **`drop` prints the way back** (`reopen <id>`), says when the task was `doing` or was an ask
    another repo can see, and wants `--reason` in those cases.
13. **`prime` lists other sessions' `doing` tasks before `next →`** — "finish or release these
    first" — and `next →` says why it leads (its `seq`, who placed it, its last log line), which is
    where `mw-3qvv4ar` already points.

### 6.3 Give the owner's words a place in the store `[flag]`

14. **A scoped queue.** `ready --cat <prefix>`, `--label`, `--under <id>`, `--for <repo>`, and the
    same on `prime`'s next block. Half of all openers carry a focus clause and today it maps to
    nothing; the agent either ignores it or rebuilds the queue in SQL.
15. **Owner questions as state, not prose.** `block <id> --owner "<question>"` (or a reserved
    label), surfaced as the first lines of `prime` and worded as an instruction to the agent: *put
    these to the owner before any other work*. `next →` skips such tasks. A lint code for a
    handoff, block reason or verify that names an owner sign-off with no such record.
16. **Reasons on the edits that reorder work.** `set --seq <n> --reason`, `dep rm --reason`,
    recorded in the log like a `drop` reason.
17. **Partial and plural reads.** `show a b c`; `show --brief` (frontmatter, body, handoff — no
    log, no comments); `show <repo>#<id>` read-only through the registry. Together these replace
    about 1,300 trimmed, looped and out-of-CLI reads.
18. **Standing rules the store can repeat.** `prime` already ends on a footer of session rules. A
    short owner-authored `[rules]` list in `config.toml`, printed there, gives "one answered ask at
    a time" somewhere to live other than a memory file. It spends `prime`'s byte budget, so it
    wants a cap.

### 6.4 The session boundary `[plugin hook]`

19. **A hook that speaks at `close` and `start`.** The plugin already ships a `SessionStart` hook.
    The hooks reference (read from the raw page, `code.claude.com/docs/en/hooks.md`) documents
    what this needs: a `PostToolUse` hook's `additionalContext` is "added to Claude's context
    alongside the tool result"; hook input carries `transcript_path` and, for Bash, the `command`;
    a `PreToolUse` hook can return `permissionDecision: "deny"` with a reason shown to the model;
    a plugin registers both in `hooks/hooks.json`. It documents no field for current context size,
    so the hook would read the last usage record from the transcript, which "is written
    asynchronously and may lag". Shape: after a `meshwork close`, if context is past
    `[session] handoff_above_tokens`, inject *"context is 470K; this store hands off above 400K —
    write the handoff on the next task and stop; do not start another."* Before a
    `meshwork start` past the line, the same sentence as a deny the agent can override by saying
    why. The threshold is the owner's number; the evidence says he draws it between 380K and 560K.
    It has not been built or run; the hook's behaviour is from documentation only. Whether a hook
    that speaks mid-session sits inside the "no notifications" fence is a ruling.
20. **The same hook can print a landing checklist** when it fires: store files uncommitted, tasks
    this session still holds in `doing`, whether the next ready task has a handoff. One
    repeated-wrap-up session ended with uncommitted changes and a handoff rewritten three times
    `[d7998371]`.

### 6.5 Things SQL showed are missing `[verb]` / `[view]`

21. **An "upstream closures" view** — tasks closed in registered repos within the window, with no
    edge to or from this store — plus one weather line in `prime`, and a stored bookmark for where
    the last look ended. This is the query of §5, written 35 times. Wording matters: the homegrown
    version's output was read as an order to consume the whole list.
22. **"Ready since"** as a column of `ready` and `attention`, and a lint code for a task ready
    longer than N days while lower-value work is taken. `close` printing what it unblocks (item 7)
    is the same fact at the other end.
23. **A zero-rows arm in the verify grammar** — `q "<sql>" rows=0`, or the narrower `children done`
    — so a check over the store parses instead of shelling out, and a refused close can print the
    rows that failed it. The 2026-08-07 scope ruling keeps the grammar outside the "bespoke query
    language" fence; whether SQL inside it stays outside is the question to put.
24. **`lint --fix <id>`**, and `lint` scoped to tasks this session touched, so one repair does not
    rewrite a store and one new warning is not lost among hundreds of standing ones.

### 6.6 Sentences for the skill `[skill]`

- A lesson from the owner about the tracker becomes a task, an edge or a config line in the same
  turn. A memory file is not visible to the next session's `prime`.
- Work planned for a later session is tasks with edges now. A harness todo list, or a numbered
  list in a handoff, is not the ledger.
- A question for the owner is asked in the session that reaches it. Writing it into a handoff, a
  comment or a block reason is not asking.
- An ask exists only as a task with `to:`. A gap found is filed that turn.
- A new ask blocks only work that cannot run without its answer; otherwise `relates`.
- Answered asks are adopted one at a time: read what the answerer wrote, close, adopt, commit.
- Before work on a task: `show <id> --docs`. A linked document is a lead; the code is the fact.
- A script that gates on blockers asks `why` or `q`; it never lists ids.

### 6.7 Considered and set aside

- **A cap on tasks per session.** Tasks closed before the wrap-up prompt run evenly from 0 to 6+;
  the owner's line is context. A count would cut short good sessions and miss the long single task.
- **Verify timing.** `close` is fast on 0.5.x. One hot incident wanted a time-budget arm for a
  cost task `[7aa9b096]`; one is not enough to add a verify kind next to the "no time tracking"
  fence.
- **`comment <repo>#<id>`.** It would save the round trips of §3.5, and it writes into another
  repo's store, which the tool does not do. Item 9 removes the reason to want it.
- **Near-duplicate title detection on `add`**, an evidence field on asks, detecting an invented
  "owner said". Two or three incidents each, and each needs judgment the tool does not have.
- **Burn-up per tree.** The complaint in §3.2 about a tree that grows every session points at it,
  and it sits on the "no burndown" fence. The session tally of item 8 and an open-children count
  on a parent's `show` are the log-derived part of it.

---

## 7. What to do first

1. **Batch keys and column names** (items 1–3). No new surface, 390 failed calls, one in four
   sessions touched by the batch refusal alone.
2. **`start` names the linked docs** (item 5). One line; the feature behind it is already built.
3. **`close` says what it leaves behind** (item 7) with the session tally (item 8). The hottest
   family in the study, and the output is all derivable from edges the store holds.
4. **`show` and `asks` print the answer** (items 9, 10). Finishes the 0.5.0 lifecycle on the
   asker's side.
5. **Rule on the three `[flag]` questions that change behaviour most**: a scoped `ready`
   (item 14), owner questions as state (item 15), and the session-boundary hook (item 19).

---

## 8. Method, and how to run it again

Every number in this document comes from `scripts/survey/`, run with `--era v0.5`; the script
that produces each section is named below.

**Index once, mechanically** (`index.py`, `batch.py`). One pass over every transcript records
each human prompt, whether
the first matches the opener, which later prompts hit the keywords, and every `q` call with a
feature count. Prompts typed mid-turn are `queue-operation`/`enqueue` records, not `user` records,
and must be folded in. Three kinds of record look like human prompts and are not — subagent
hand-backs, compaction summaries, cross-session messages; leaving them in inflated the selection
from 194 to 221 sessions. A session's era comes from the date its repo's `.meshwork-version`
first held a 0.5.x pin.

**Count before delegating** (`telemetry.py`, `cohort.py`, `names.py`, `drill.py`, `sql.py`).
Everything in §2, §3.1, §3.9 and the first half of §5 is regex and arithmetic over tool calls,
results and per-message token usage. The session-boundary finding and
the naming seams needed no reader at all, and knowing them first is what made the analysts' brief
specific.

**Give analysts a reader, not transcripts** (`read.py`). A selected session is 2–20 MB. The reader prints, for
each selected prompt, the last 14 events before it, the prompt, and the first 18 after; an event
is an assistant text or a tracker-relevant tool call or result, and everything else folds into a
count. That is about 13 KB per session. It scrubs repo names and id prefixes on the way out, so
anonymity is a property of the pipeline and not of each analyst's care. Two more modes serve the
other tracks: every tracker event in order, and each `q` call with the text around it.

**The brief.** What worked, in order of how much it mattered:

- *A primer and a list of what already exists.* Without "`show --docs` exists", analysts propose
  it; with it, "the feature is unused" becomes a finding.
- *A codebook built from a sample read by hand*, with two codes that are not friction: `K`, not
  about the tracker (26 of 196 records — the keyword filter's false positives, and analysts need
  permission not to force a reading), and `P`, the tracker helped.
- *One record per incident, not per prompt*, as a JSON line with a turn number, a heat score, and
  `remedy` — where the correction went. `remedy` produced §3.8.
- *Two separate fields*, `tool_gap` (what the tracker printed, allowed, hid or lacked) and `lever`
  (one concrete change), with "`none` beats an invented lever" stated.
- *A budget*: one default render per session, at most two widenings, `conf: low` over guessing.
- *Privacy as hard rules with examples* ("a benchmark run", never the domain noun), and a
  self-check before finishing.

The codes: **A** session boundary · **B** scope splitting · **C** missing edge · **D** asks ·
**E** owner decision · **F** priority and focus · **G** task content not read · **H** wrong ledger ·
**I** close integrity · **J** tool mechanics · **K** not about the tracker · **P** the tracker
helped.

**Batching.** Twelve analysts on a smaller model: eight friction batches of 12 sessions
(≈150 KB of rendered windows each), three SQL batches of 15–16, one happy-path batch of 9;
sessions dealt round-robin by repo and date so no batch is one repo's week. About 1.8M tokens in
all, two to three minutes each.

**Validation** (`aggregate.py`). A name-and-id scan over every output file and over this document
(clean). Three sessions read by hand
before the survey were coded independently by analysts and matched; two more records were
re-rendered and matched. Every tool behaviour a proposal rests on was reproduced against the 0.5.3
binary in a scratch store. One analyst claim failed that check and is not in this document. The
wrap-up classifier was sampled: 24 of 24 matches were wrap-up prompts, and it misses a few
("you're almost out of context window"), so 186 is a floor.

**Limits.**

- One owner, one register. Heat measures his emphasis, and the prompts are his view of what went
  wrong.
- Two repos dominate (§1). The asks and SQL findings lean on the repo that consumes the most.
- The keyword filter misses follow-ups without those words: 186 sessions got a wrap-up prompt and
  the keywords caught 159 sessions of every kind. A rerun should select on *any* later prompt.
- Coding was single-pass by a model, with spot checks and no second coder. Family counts are good
  to the nearest handful; the mechanical counts are exact for the patterns they match.
- "Before 0.5.x" in §2 mixes binary versions and is not the earlier study's corpus; the two
  studies' percentages are not directly comparable.
- The sessions that went well were sampled (9 of 152), not surveyed. What a clean session costs
  the tracker in small friction is under-measured.
