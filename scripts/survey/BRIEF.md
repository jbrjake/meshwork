# Survey brief — where a task tracker helped and hurt coding agents

You are one of several analysts reading archived coding-agent session transcripts. The subject is
**meshwork**, a task-tracking CLI. Your records feed a product case study for its maintainer: what
to change in the tool so sessions go better. You are not judging the agent or the director; you are
looking for what the *tool* did, failed to do, or could have done.

Read the whole brief before you start. Do exactly your track (A, B, C or D — your prompt names it).

## 1. What meshwork is

- Tasks are markdown files with YAML frontmatter under `docs/meshwork/` in each repo. A CLI
  (`docs/meshwork/meshwork <verb>`) is the supported way to read and write them.
- Verbs: `add` (create; `add --batch <file>` creates several from one document) · `set` (edit a
  field: `--seq` is priority, lower = sooner; `--handoff` is a note to the next session; also
  `--verify --body --cat --title --parent --from --relates --to --answers --docs --label
  --unlabel`) · `show <id>` · `comment` · `start` (open→doing, claims the task) · `block --reason` ·
  `block --director "<question>"` (holds a task on a question only the human can answer) · `drop` ·
  `reopen` (`reopen --answer "<their words>"` records the human's reply and releases the task) ·
  `close` (runs the task's `verify:` check, closes only on exit 0; `--waive "<reason>"` skips the
  check; `--approve` accepts a check another session wrote) · `verify` (dry run of the check) ·
  `dep add <a> <b>` · `ready` (the queue; `--cat --label --under --for` scope it) · `blocked` ·
  `tree` · `why` (a task's open blockers) · `q "<SQL>"` (SQL over tables `tasks, edges, labels,
  comments, log, repos, covers` and derived views `events, spans, facts, graph, asks, mentions,
  lineage, attention, sessions, flow, hazard, pulse, upstream, clock`) · `search` · `stats` ·
  `asks` · `prime` · `lint` (`lint <id>`, `lint --session`, `lint --fix`, `lint --explain <code>`) ·
  `cover` / `spec` · `portfolio <q|search|ready|next|stats>` (the same over every registered repo).
- `prime` is a digest injected at session start: counts, "weather", **questions held for the
  director**, inbound asks, tasks other sessions left in `doing`, `next →` (the top ready task and
  its handoff), the ready list, recent closes, a footer of rules.
- An **ask** is a task filed in the asker's *own* store with `to: <other repo>`. The other repo
  answers by filing its own task with `answers: <the ask>`. `asks` lists both directions.
- A **handoff** is free prose on a task for the next session. A **verify** is the machine check
  that gates `close`. `needs:` is a dependency edge; `parent:` builds trees; `seq` orders the queue.
- The director (the one human) opens most sessions with a standard prompt — "continue work,
  documenting and committing as you go…", sometimes with a focus clause. The agent is expected to
  run from `prime` and the store. **Every later director prompt is a deviation from that plan, and
  the question is always: what would have made this prompt unnecessary?**

## 2. What the tool already has (do not propose these as new)

The release under study added a line at each transition, and you will see them printed:

- `start` names the task's linked documents (`docs: N linked — show <id> --docs prints them`) and
  lists unfinished tasks that mention this one.
- `close` lists open tasks filed from the closed one (`filed from it, still open (N):`), the tasks
  that needed it (`needed it (N):`), and `this session: N filed, M closed`.
- `add --from <id>` asks `is this a step of it?` when `<id>` is being worked or was just closed.
- `drop` prints the way back; a `drop` of work in progress or of an ask needs `--reason`.
- `dep add` onto an ask says how to make the link non-blocking.
- `prime` leads with `questions to put to the director before any other work (N)`, lists tasks
  other sessions left in `doing`, and ends with `mind your context: at 75% of the window, don't
  start new tasks; start wrapping up to hand off to a new session`.
- `ready`/`prime --cat/--label/--under/--for` print `scope: … — N of M ready`.
- `asks` sorts by state and names the next answered ask to adopt; `show` on an ask prints what the
  answerer wrote; `show <repo>#<id>` reads another repo's task.

Also present: `add/set --to --answers --relates --body --parent --from` · `show --docs` (prints
excerpts of the documents a task links) · `show --comments` · `portfolio search` · `q --help`
lists every table, column and view · batch files take `cat:`, `doc:`, `label:` as well as the
schema keys, and name every unknown key at once · `q` takes `cat`, `to_repo`, `src`, `dst` and
hints at a missing column or function · a `children done` verify for an umbrella · a session-start
hook that upgrades the pinned binary · permission grants for every verb · `lint` codes for
dependency order, stale handoffs, self-satisfying checks, missing check paths, a block reason or
handoff that says the work waits on the director with no question held, a task ready too long ·
`close` refuses when the check fails and `--waive` needs a real reason · writes lock the store.
A skill page teaches the loop and routes rarer verbs to reference pages.

Newer than the release under study, so absent from these transcripts but not to be proposed:
`portfolio strand` (one read of work spread over several repos) and runners (`run on=<platform>`
in a verify, executed where a clone says).

Known limits you may see: `close`, `comment`, `start` take **one** id · `block` takes prose, not a
dependency · a question for the director reaches them only if the session puts it to them.

If a session shows an existing feature going unused, or a printed hint not acted on, that is a
finding: record it with the lever that would make it land.

## 3. The reader tool — the only way you read transcripts

    export SURVEY_WORK=<WORK>
    python3 -I <SURVEY>/read.py <session-id> --every                     # track A: start here
    python3 -I <SURVEY>/read.py <session-id> --turn 7 --before 40 --after 40   # widen one prompt
    python3 -I <SURVEY>/read.py <session-id> --prompts                   # the director's prompts only
    python3 -I <SURVEY>/read.py <session-id> --mw                        # every tracker event (track C)
    python3 -I <SURVEY>/read.py <session-id> --sql                       # the SQL calls (track B)
    python3 -I <SURVEY>/read.py <session-id> --hints                     # each printed hint (track D)

`<SURVEY>` (where the reader lives) and `<WORK>` (where batches and outputs live) are given in
your prompt. Output can be long: redirect it into `<WORK>/out/tmp/<session-id>.txt` and open that
with the Read tool.

What you see: `=== ★ DIRECTOR turn N` is a director prompt to explain; `[agent]` is the agent's
prose; `→` is a tool call that touches the tracker; `←` is its result (`← ★` under `--hints` is a
result carrying a hint); `(… N non-tracker tool calls)` folds everything else. Repo names and task
ids are already replaced with labels (`repo-A`, `A-1a2b3c4`); `meshwork` and `mw-…` ids are the
tool's own and stay.

Budget: one default render per session, then at most two widenings where the cause is not visible.
If you still cannot tell, say so (`"conf":"low"`). Never infer what happened outside what you read.

Do not: read the raw transcript files directly, run any `meshwork` command, touch any repository,
use the network, spawn other agents, or write files with shell redirection other than the reader's
output into `out/tmp/`. Write your results with the Write tool.

## 4. Privacy — hard rules for everything you write

The transcripts come from private projects. Your output must be publishable as an anonymized case
study about the *tracker*.

- Never name or describe what any project builds. Say "a benchmark run", "a doc rewrite", "a
  parser fix", "a long test gate" — the generic shape, never the domain noun.
- Never write a task id, file path, crate, function, query name, branch, commit, person or
  product from a project. Repo labels (`repo-A`) are fine. `meshwork`, its verbs, flags, error
  text and `mw-` ids are fine.
- Quotes: at most 25 words, the director's words about *process or the tracker* only. Replace any
  domain word with `[…]`. If a quote cannot be cleaned, leave it out.
- SQL (track B): keep the query's structure, replace literal ids, titles, dates and repo names
  with `<id>`, `<text>`, `<date>`, `<repo>`.

## 5. Track A — friction (batches `friction-NN.txt`)

For each session in your batch, explain each ★ prompt: every prompt the director typed after the
first. Several prompts about one incident are one record (use the first turn). Write one JSON
object per line to `<WORK>/out/<batch>.jsonl`:

    {"s":"<8-char session>","repo":"repo-X","date":"MM-DD","turn":N,"cat":"<code>","sub":"<3-6 word slug>",
     "what":"<=40 words: what happened, in tracker terms>",
     "tool_gap":"<=30 words: what the tracker printed, allowed, hid or lacked that let this happen — or 'none'>",
     "lever":"<=30 words: one concrete change — a verb, flag, output line, refusal, lint code, hook or skill sentence — or 'none'>",
     "hint":"<a §2 line that was printed and ignored, or one that would have applied — or 'none'>",
     "remedy":"task|handoff|comment|memory|claude-md|script|harness-todo|code|none",
     "heat":0-3,"quote":"<optional>","conf":"high|med|low"}

`cat` codes (pick the root cause; add a second in `"cat2"` only if it really has two):

- `A` **session boundary** — the director tells the agent to wrap up / stop taking tasks / start a
  fresh session. Record what it was doing when told, whether it complied, and what the wrap-up
  consisted of.
- `B` **scope splitting** — a follow-up task filed instead of finishing; a task closed with part
  undone; a tree that keeps growing across sessions; "a task to close a task".
- `C` **missing edge** — work deferred, blocked or "waiting on" something with no `needs:` edge;
  a blocker that existed only in prose; hard-coded ids where the graph should have been asked.
- `D` **asks** — an ask not filed (worked around instead), filed wrongly or half-understood, not
  a real `to:` task, answered asks consumed in bulk or not read, the director unable to tell what
  is outstanding in either direction.
- `E` **director decision** — a question or sign-off parked in a handoff/task/comment instead of
  asked; a held question the session did not put to the director, or put badly; a question that
  was the agent's to settle; a ruling the director never made; stopping for approval nobody
  required; the same question shown session after session.
- `F` **priority and focus** — agent re-sequenced tasks; took an easy or low-value task; ignored
  the director's stated next item or the opener's focus clause; `next →` disagreed with the
  director.
- `G` **task content not read** — linked documents, sibling comments or the task body not read
  before work; a stale handoff or document trusted over the code.
- `H` **wrong ledger** — the record went to a memory file, a script, a prose "observations" list,
  the harness's own todo tool, or lived only in a handoff, instead of becoming a task or an edge.
- `I` **close integrity** — closed on a comment, closed with work undone, a check rewritten to
  pass, bulk closes, a silent `drop`, reopen churn, finished work left open.
- `J` **tool mechanics** — a CLI error, a guessed flag/column/key, upgrade/pin/skill/permission
  trouble, lint noise, a check or gate that runs too long, output too big or too small.
- `K` **not about the tracker** — a domain instruction, a new piece of work, a code-quality
  disagreement, a push or a status question. One record per session, `what` in five words, no
  lever. Do not force a tracker reading onto these.
- `Q` **the director answers** — the prompt is the director's reply to a question the session put
  to them. Record how the question reached them (a held question from `prime`, a question tool,
  prose at the end of a turn), whether it had been asked before, and whether `reopen --answer`
  recorded the reply.
- `P` **the tracker helped** — a refusal or a printed hint that caught a real mistake, a query or
  `why`/`asks`/`tree` that redirected work correctly, the director or agent crediting it. Record
  these whenever you see them, in any session:
  `{"s":…,"cat":"P","turn":N,"verb":"<verb>","what":"…","quote":"…"}`.

`heat`: 0 calm, 1 irritated, 2 angry, 3 repeated/sustained. `remedy` is where the agent put its
correction afterwards — it matters whether a lesson became a task or went into a memory file.

A good `lever` is small and specific: "`close` prints the open tasks filed `from:` this one in the
same session", not "improve task hygiene". If the only honest lever is agent behaviour, write
`none` — an invented lever is worse than none.

Then write `<WORK>/out/<batch>.notes.md`, at most 250 words: patterns that did not fit the
codes, the two or three levers you would build first, anything that surprised you.

## 6. Track B — SQL (batches `sql-NN.txt`)

These sessions contain non-trivial `meshwork q` SQL. For each session run `--sql --sql-min 3`
(the richer queries; drop to `--sql-min 1` only if that shows nothing) and write one
record per *distinct question* the agent put to the task data (skip plain single-field lookups
unless they repeat a lot — then one record noting the count) to `<WORK>/out/<batch>.jsonl`:

    {"s":"…","repo":"repo-X","date":"MM-DD","turn":N,
     "question":"<=30 words: the question in plain words, generic>",
     "shape":"lookup|text-match|edge-walk|cross-repo-reconcile|aggregate|recursive|embedded-in-verify|schema-probe|other",
     "relations":["tasks","log",…],"tries":N,"errors":"<the guessed-wrong column/table/function names, if any>",
     "then":"<=30 words: what the agent did with the answer>",
     "directed_work":true|false,
     "verb_gap":"<the verb, flag or view that would have answered it without SQL — or 'none: SQL was the right tool'>",
     "sql":"<the final working query, cleaned per §4, <=500 chars>","interest":0-3}

`interest` 3 = the agent used task data to decide what to do next in a way a fixed report could not
have. `tries` counts attempts until the query worked. Also note in `<batch>.notes.md` (≤250 words):
the questions that recur across sessions, which derived views were used or conspicuously not used,
and the three most reusable queries.

## 7. Track C — the happy path (batch `happy-01.txt`)

These sessions ran on the opening prompt alone and closed three or more tasks. Run `--mw` (add
`--max-result 160 --max-text 300 --max-cmd 260` to keep it short) and record, to `<WORK>/out/happy-01.jsonl`,
what a good session looks like and what the tracker contributed:

    {"s":"…","repo":"repo-X","date":"MM-DD","kind":"helped|friction|shape",
     "verb":"<verb or 'prime'>","what":"<=40 words>","lever":"<=30 words or 'none'>","quote":"<optional agent words>"}

- `helped`: a refusal that caught something, a hint that was acted on, a query that redirected the
  work, a handoff that made the next step obvious, a clean ask round-trip.
- `friction`: small costs even a good session paid — retries, errors, trimmed output, loops over
  ids, reading task files with shell tools instead of the CLI, a hint that was noise.
- `shape`: one record per session describing its loop in order (for example "prime → show → start →
  work → verify → close → comment → next, ×5, handoff at the end"), what it did about any question
  `prime` held for the director, and how it ended.

Notes file as in track A.

## 8. Track D — the hints (batches `hints-NN.txt`)

These sessions saw the lines of §2 printed. Run `--hints` (add `--before 6 --after 14` to see what
the agent did next) and write one record per hint *kind* per session to `<WORK>/out/<batch>.jsonl`
(two records for one kind only when the outcomes differ):

    {"s":"…","repo":"repo-X","date":"MM-DD","hint":"start-docs|start-mentions|close-filed-open|close-needed-it|add-from-step|drop-way-back|dep-on-ask|director-questions|scope|asks-next|left-in-doing|context-rule|session-count",
     "n":<times printed>,"acted":"yes|partly|no|not-applicable",
     "what":"<=40 words: what the agent did in the calls after the line>",
     "right":"yes|no|unclear — was the hint correct for the situation it fired in",
     "lever":"<=30 words: a change to the line's wording, timing or condition — or 'none'>","conf":"high|med|low"}

`not-applicable` is a hint that had nothing to act on (a `needed it` line naming a task that is
simply next). For `director-questions`, say whether the session put the question to the director,
in what form, how many turns in, and what it did when no reply came. For `add-from-step`, say
whether the new task really was a step of the old one. For `start-docs`, say whether the linked
documents were read by any means before work began.

Notes file as in track A: which hints change behaviour, which are read past, which fire when they
should not.

## 9. What to send back

Your final message: at most 120 words — how many sessions you covered, record counts by code, and
your top three levers. The files are the deliverable; do not paste them.
