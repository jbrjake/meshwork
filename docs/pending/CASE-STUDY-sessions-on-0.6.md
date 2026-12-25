# Case study — sessions on meshwork 0.6

**Status: findings and proposals, written 2026-12-24. The director ruled three in the same day,
and `meshwork tree mw-x1fsgma` lists their tasks: item 19, the reference half of item 4, and two
sentences for the skill root (the first of item 30, and one that keeps a declined question
blocked). The rest of §8 waits on him and is not filed.** Source: an archive of
Claude Code session transcripts from the twelve repos running v0.6.0, the coordinating
repo among them, and from this one since the tag: 410 sessions, 2026-12-07 → 2026-12-24, 12,706
tracker commands. Other projects appear only as counts and as generic descriptions of what
happened to the tracker; no project, task, file or domain is named. Session citations are the
first eight characters of a transcript id, `[like this]`.

`../archive/CASE-STUDY-sessions-on-0.5.md` asked what the director still had to type on 0.5.x, and
0.6 was built from its answers. This document asks what those changes did, what is left, and
what the changes themselves cost. The numbers across every release are in
`../archive/FIELD-STUDY-adoption-by-version.md`. Companion scripts: `scripts/survey/`.

**The one-paragraph version.** 0.6 worked. Of the four sentences the director was typing on 0.5,
*stop* has all but gone (a wrap-up prompt in 5% of sessions, from 28%), and *finish it*, *ask me*
and *not that one* together are 49 incidents in 177 sessions read. Two sessions in three now run
on the opening prompt alone. What he types now is mostly **answers**: 90 of the 373 coded records
are him replying to a question, and that is where the tool is thinnest. A question reaches him
through `block --director` about one time in four; the rest travel as prose at the end of a turn
and his reply is saved as a hand-made comment, a memory file, or a task filed only to carry it. A
question he declines has no state, so it leads the next session again: a third of sessions opened
with a held question, one question led 51 of them, and in two thirds of those sessions he typed
nothing at all. Things only he can *do* (run a release, install a tool, approve a close) have no
held form. Second, **work that crosses stores is still half blind**: a dependency on another
repo that is not an ask is invisible to the repo that owes it, and the coordinating repo's
sessions rebuilt the same recursive query four times to say where a program stood. Third, a
cost: the lines 0.6 prints at `start`, `close` and `add` are acted on about half the time, two of
them are wrong more often than right, and agents pipe nearly every command through `tail`, which
now hides the status line behind the hints. A closed task takes 13.5 tracker commands where it
took 10.9, and `show` alone is 46% of everything tracker verbs print. The proposals are, in
order: give the director's words three more forms (not now, an answer to a question nobody held,
a thing to do); print less and print the status last; quiet the hints that are wrong; make rank
relative; make a need on another repo visible to it.

---

## 1. What was studied

**Selection.** Every session on 0.6 in which the director typed again after his first prompt. The
0.5 study selected on keywords; this one reads them all.

| | sessions |
|---|---:|
| on 0.6, with at least one human prompt | 410 |
| …ran a tracker command | 390 |
| …the director typed nothing after the first prompt | 233 (57%) |
| …he typed again: read closely and coded | **177** (542 later prompts) |
| open with the standard prompt | 289 |
| …and ran on it alone | 184 (64%) |

Three more sets were read: the 27 sessions holding a query with three or more SQL features, 11
sessions that ran on the opening prompt alone and closed three or more tasks, and the 24 sessions
that saw the widest range of the lines 0.6 prints at a transition.

**Coding.** Seventeen analyst agents read the sessions through a windowed reader that shows what
the agent did before and after each prompt, keeps only tracker-relevant tool calls and replaces
repo names and task ids with labels. 373 friction-track records, 87 SQL records, 53 happy-path
records, 149 hint records. Method and the brief are in §10.

| code | what the prompt was | records | at heat 2+ |
|---|---|---:|---:|
| K | not about the tracker: new work, a domain correction, a push | 98 | 15 |
| Q | the director answering a question | 90 | 1 |
| P | the tracker helped (recorded wherever seen) | 76 | 0 |
| A | session boundary: wrap up, stop, hand off | 24 | 11 |
| E | a decision or action of his, mishandled | 18 | 5 |
| J | tool mechanics | 13 | 6 |
| F | priority and focus | 12 | 4 |
| D | asks: not filed, or their state not visible | 11 | 4 |
| H | wrong ledger: a known gap or a ruling left in prose | 11 | 2 |
| C | missing edge | 6 | 0 |
| G | task content not read | 6 | 2 |
| I | close integrity | 5 | 3 |
| B | scope split | 3 | 1 |

109 incidents were friction with the tracker (A through J), in 177 sessions. Of the 54 heated
incidents, 15 had nothing to do with the tracker. The 0.5 study read 96 sessions chosen for a
keyword and recorded 196 incidents; the selections differ, so the two counts are not a rate.

**Concentration.** Four repos hold 63% of the sessions. The coordinating repo is 88 sessions and
52 of the 177 read: its director prompts are 42% of all later prompts, and most of §4.1 comes
from it. Where a finding rests on one repo it says so.

---

## 2. What 0.6 changed

The four sentences of the 0.5 study, then and now.

| | on 0.5 | on 0.6 |
|---|---|---|
| **stop** | a wrap-up prompt in 28% of opener sessions, at a median 483K tokens | in 5% (14 of 289), at 693K; never said twice |
| **finish it** | filing as a way to stop, closing as a way to move on | 3 scope-split records, 5 close-integrity, 11 gaps left in prose |
| **ask me** | questions parked in handoffs and block reasons | 22 questions held with `block --director`, 31 answers recorded with `reopen --answer`; 18 mishandled |
| **not that one** | `next →` against the stated focus | 12 records; `ready` scoped in 13% of sessions, `prime` in 7% |

The rule that replaced the session-boundary machinery is one line in `prime`'s footer and the
skill, and nothing measures a session's context. It was enough for sessions that run on their
own: the wrap-up prompt fell by a factor of five. Where it still fails is the long session the
director is steering (§3.5).

What sessions typed of the surface 0.6 added, of 390 that ran a tracker command:

| | sessions | uses |
|---|---:|---:|
| `lint --session` | 277 (71%) | 902 |
| `asks` | 224 (57%) | 363 |
| `show --docs` | 157 (40%) | 190 |
| `add --from` | 94 (24%) | 177 |
| `add --batch` | 76 (19%) | 195 |
| `ready` with a scope | 49 (13%) | 67 |
| `show <repo>#<id>` | 39 (10%) | 68 |
| `reopen --answer` | 27 (7%) | 28 |
| `prime` with a scope | 26 (7%) | 33 |
| a `children done` verify | 24 (6%) | 39 |
| `block --director` | 23 (6%) | 23 |
| `lint <id>`, `lint --fix <id>`, `set --label`, the `upstream` view | 1 to 3 each | |

`show --docs` is two repos: 96 of its 157 sessions. `lint --session` became part of ending a
session. The scoped queue is used far less often than the director states a focus: 165 of the 289
standard openers carry a focus clause.

---

## 3. The director's side of the store

### 3.1 Most answers are to questions nobody held

90 times the later prompt was the director answering. In about a quarter the question had been
held with `block --director` and `reopen --answer` recorded his words. Every one of those round
trips was clean: the block line prints the exact command and agents used it verbatim. One session
put seven numbered calls to him and recorded seven answers from a single reply.

The rest were answers to questions put in prose at the end of a turn: "yes" to an offer to file
something, a pick among options, numbered rulings on numbered questions, a sign-off. Nothing was
held, so `reopen --answer` did not apply, and the reply became whatever the agent made of it: a
comment headed RULED, a line in a new task's body, a handoff, an appended section of a document,
a memory file. One session filed, started and closed a fresh task for each ruling in a run of
them, only to give each a place `[f355664b]`. `reopen --answer` on a task that holds no question
is refused (§9), and there is no other verb for the director's words.

The prose route also loses the question. More than ten replies were a letter, a digit or "yes and
yes". `reopen --answer` stores what he typed, so the store holds `"a"` and the options it chose
among are in a transcript. One session rebuilt a day-old question's options from the previous
session's transcript before it could use his answer `[1bd73f6c]`; another recovered a plan he had
been advised of two days earlier by searching raw transcripts `[2ebab8dd]`. A third found that
several rulings on record as the director's were its own option labels, which he had picked and
then disowned: "you chose […], not me. go back through session histories." `[18fe4204]`

When a question does reach him, its form matters as much as its channel. "YOU CAN'T PRESENT
THINGS TO ME WITHOUT GIVING ME TRADEOFFS, PROS AND CONS" `[5c197846]`. A one-word approval of a
held item with no statement of what the word would trigger sent one session into a push he had
not meant: "why were you pushing?" `[b1d2e055]`.

### 3.2 A question he declines comes back

`prime` leads with every held question and says to put them before any other work.

| | |
|---|---:|
| sessions whose digest led with a question | 139 of 410 (34%) |
| …in which the director typed nothing after the opening prompt | 91 |
| …with a question-tool call | 42 |
| …with a `reopen --answer` | 20 |
| distinct questions shown | 37, in 10 repos |
| …answered with `reopen --answer` in these sessions | 17 |
| …not answered | 20, which led 152 sessions between them |
| sessions the most-shown question led | 51 |
| questions shown at seven days or older | 6 (the oldest at 22) |

Two different things are in that table. In 91 sessions there was nobody to ask: he had typed the
opening prompt and left, and the session did the right thing, which was to say so and work on
(those sessions closed a median two tasks). The line still cost each of them its lead position
and usually a paragraph of the closing report.

The other is the question he has seen and does not want to answer yet. That reply has no state.
In at least five sessions read he said "later" or "not now"; each time the agent wrote a comment,
the task stayed blocked, and the next session's digest led with the same question as if it had
never been asked `[2a2e4570, b60e2743, 980460d8]`. `reopen --answer "not now"` is worse: it
records the words and releases the task to `open`, where `ready` offers it as work (§9). This
repo's own two held questions were put to him again on the day this was written, at 22 days old,
and declined again.

The hints analysts found the wording contributes. "Put to the director" was read as "have read":
in most sampled sessions the question was first raised in the closing message, after the work,
sometimes pointing at an explanation "above" that he could not find: "i don't know what 'above'
means, is it buried in your scrollback?" `[c56a92e1]`. Where a session asked with the question
tool in its first reply, the round trip took a minute `[7c3fa70d, 85f0a6c9, 3aed4ea0]`. The
reverse also costs him: asked what waited on him, he was handed held items mixed with work that
was the agent's to do: "isn't that for you to do?" `[a1829a73]`. Nothing in `prime` says that
nothing waits on him.

### 3.3 Things only he can do

At least eight of the answers were not answers. He had run a release, installed something, signed
in or carried out a manual test, and typed "done". None had been held. They sat in a handoff, a
closing paragraph, a block reason. `block --director` takes a question and its text says so; a
request for an act fits it badly, and agents did not reach for it.

The cost shows in the E records. Three times `director-gate-in-prose` flagged a handoff that said a task waited on him, and the agent reworded
the handoff until lint passed or passed over the warning; in one of them he volunteered the
missing access the next day, unasked `[18fe4204, b6becb99, 0c4fcd1f]`. Lint clears on any
rewording, and its text offers a question, not a request.

**His sign-off is the worst-served act.** In four sessions a task's verify waited for a line "the
director writes" in the task file, a shape the skill's reference teaches for an act that is his.
He does not edit task files. One session wrote the line itself, quoting him; in three he had to
say so in chat: "dude record it yourself, you have my permission"
`[d360b334]`; "close the task, you have my approval to add that line" `[0c4fcd1f]`; and, after
the harness refused the agent's edit of the file, "i approve you closing [the task] on my behalf.
please try again." `[b1d2e055]`. The same reference gives the check that works, the
`director answered` line `reopen --answer` writes, and no session used it.

### 3.4 Whose ruling it was

A task body carried a "pick" attributed to the director; a later session built on it and closed,
and he rejected the work: the pick had been an earlier session's `[0faff432]`. A dropped task and
a document header were presented to him as his deliberate choice; the log showed a session had
dropped it on its own `[0591c568]`. A session told him a design question waited on him by
repeating a document's open item; earlier rulings had settled it `[42e73dc9]`. Another put a
document's line against his own words as a call for him to make: "resolve that, THEN ask me
again" `[82d6ca91]`.

The store has one mark of his words, the comment `reopen --answer` writes. Everything else that
claims to be a ruling is prose a session typed, and nothing checks a new question against what he
has already said.

### 3.5 Stop

Twenty-four records, eleven heated. In most the tracker did its part: the session complied,
released its claim, wrote a handoff. What remains:

- **A large task started late.** The heated ones are not sessions that ran alone. They are long
  sessions he was steering, deep in their window, that began something big: "I NEVER TOLD YOU TO
  START NOW!" `[8b50a4f2]`; "YOU HAVE TO SET UP A FRESH SESSION FOR THE REVIEW!" `[4dc04b0c]`;
  two more told at 750K and 850K tokens. The rule is told once, in a digest read hours earlier,
  and `start` says nothing.
- **Handing a task back has no name.** In two heated wrap-ups the agent searched `--help` for
  release, unclaim and stop before finding that `reopen` does it `[6b37500a, 0591c568]`.
  `meshwork release <id>` answers with a tip about `tree` (§9).
- **A close that cannot finish.** A cold build ran into the five-minute limit on `close` and left
  the task in `doing` while he waited `[f6f68f8e]`; another session prebuilt its tests to get
  under the limit. 24 standalone closes took over a minute and 2 hit the limit.
- **Lint at the door.** Told to wrap up, one session spent six minutes clearing
  `handoff-cites-closed` and `implicit-edge` findings on its handoffs before he said it again
  `[ce030d4a]`. Both codes are report-only; nothing in the output says so at that moment.
- **The opposite error.** One session declined a ready task "for context" with most of its window
  left: "There is no justification for refusing to finish" `[bf9761e4]`.

---

## 4. Work that never reached the store, and work the store cannot see across

### 4.1 Across stores

**A need that is not an ask is invisible to the repo that owes it.** Dependencies on another
repo's tasks were filed as bare `needs:` edges. The owing repo's `why`, `graph` and `prime` count
its own edges, so tasks that dozens of others stood behind showed nobody waiting, and were not
worked: "The work isn't happening in [repo-C] because it is not seeing that anyone needs it"
`[1a48b56e]`. The agent then filed ten asks. In another session a task that 51 tasks in four
stores waited on showed `unlocks 0` in its own store, and a text search for the program missed it
twice: "wtf you were supposed to follow the task tree" `[f5726530]`. Since the release, HEAD
counts what other stores wait on in a store's own reads. What is still open is the first half: an
edge into another store with no ask behind it is accepted without a word.

**Where a program stands.** One status answer took 21 `portfolio q` calls, four of them refused:
"It is absurd for you to not be able to readily answer something like this with meshwork."
`[1a48b56e]`. Four sessions rebuilt the same recursive query, and one drifted by six tasks from
the last. `portfolio strand`, added since the release, is that read.

**An ask cannot be made urgent.** He wanted a new ask worked first. The agent ranked it first in
the cross-repo order; `portfolio next` skips asks and the target repo's digest led with other
work `[0f3b3cf5]`. Two more records are him unable to tell from the asking side whether an ask
was seen, taken or answered `[dc52a5e6, d62185bf]`.

**A read that writes.** `portfolio ready`, `next` and `seq` drop finished entries from the
cross-repo order file as they read it, by ruling, and say so on stderr. Twice that went wrong. A
`portfolio ready` pruned the file while it held another session's uncommitted placement, and he
believed the placement lost; it was rebuilt from transcripts over nine prompts `[7ff43e48]`.
Another session saw a clean file turn dirty, took it for damage and re-added the lines until he
said "the lines are gone intentionally" `[2e8862ba]`. Neither agent's output of the command
showed the stderr line, and it does not say the rewrite is meant to be committed.

**An ask that was not filed (6 of the 11 D records, three at heat 3).** A session meets a missing
tool, a refused resource or a defect in a sibling repo, works around it and mentions it in its
report. "HAVE YOU EVEN FILED A REQUEST" `[bab52ce5]`; "you should have already filed requests for
features that would. this is FUNDAMENTAL" `[826e5dfb]`. The tracker has no moment at which it
could have noticed. The skill teaches asks on a reference page whose trigger is "before you file
an ask", the step these sessions never reached. One session judged a sibling's defect "not filed,
nothing blocked" `[53b8d55f]`; another asked his permission to file one `[e8a103ae]`.

### 4.2 In one store

**A known gap left in prose (11 H records).** The agent knows something is unbuilt, unmeasured or
wrong, writes it into a comment, a handoff or the deliverable itself, and reports done. He asks
where the task is: "why is nothing filed for it still being slow?" `[4c4acb63]`; "what is the
followup task and how is it tracked in the overall tree?" `[91d59f37]`. Every one was filed the
moment he asked. `close` printed `this session: N filed, M closed` in each and it changed nothing.

**A follow-up filed outside its tree.** Twice a gap found while working a program was filed
beside the program, where the program's `children done` check could close without it: "it scares
me when you say no other job waits for it" `[f7a37f06]`. `add --from` asked whether the new task
was a step of the old one. It did not say where the new task had landed.

**Where the lesson went.** After a correction the agent's remedy was a task 75 times, a comment
35, a memory file 31 and a handoff 30. At heat 2 and above memory leads: 15, against 10 handoffs
and 7 tasks. One of those came back: a never-again instruction was saved to memory narrowed to
one cause, and a later session followed the memory and repeated the harm: "I already told that
project to stop doing this last time!" `[0f3b3cf5]`. Across all 410 sessions, 180 wrote to a
memory file (688 writes, 125 new files). The harness's todo tool, the other ledger of the 0.5
study, was not called once.

**Priority (12 F records).** A top-ranked task was a stub, and session after session passed over
it for smaller items below: "A high priority task that lacks detail means the priority is
fleshing it out!!!!" `[0591c568]`. Two are a focus that lived only in his head: a release's scope
`[a2fc46f7]`, and a large body of work in flight across sessions that the queue head did not
reflect `[95c32ded]`. Four are the cross-repo order: it lives in each store's `seq` and in the
portfolio's order file, the two disagree, and a ranking built by script outside the tracker put
trivial work first: "YOU VIOLATE THE COMPLETE PROCESS IF I HAVE TO HAND TUNE IT LIKE THIS!"
`[d2e0f023]`. That last is evidence for the rubric question this directory already holds, not a
new proposal.

**A check that passes with the work undone (5 I records, 3 heated).** A requested merge of two
designs was filed narrower, with a verify that only required old phrases to be gone. It closed in
twenty minutes and weeks of work were built on it: "I TOLD YOU WEEKS AGO TO UNIFY THEM AND YOU
TOLD ME YOU DID" `[8b50a4f2]`. A research task closed on `exists <file>` while the file asserted
something it had not checked `[632ee395]`. `start` warns that a verify is already green; twice
the warning was read and the task closed on it anyway.

**A gate the verify does not name.** A finished task was held open for a long remote run its
verify never mentioned, required by a line an earlier session had written into that repo's
CLAUDE.md: "HOW CAN THE CLOSE DEPEND ON SOMETHING MESHWORK DOESN'T VERIFY????" `[c2066bdb]`. In
this repo, three tasks with passing verifies were held behind the gate's perf section on a loaded
machine: "YOU CAN'T JUST LEAVE THE TASKS OPEN INDEFINITELY" `[a2ed396f]`.

---

## 5. The lines 0.6 prints

Printed in 410 sessions, and what 24 sampled sessions did next.

| line | printed | sampled: acted on | sampled: judged right for the moment |
|---|---:|---|---|
| `close`: `needed it (N)` | 242 | 13 of 16 | 16 of 16 |
| `ready`/`prime`: `scope: …` | 118 | 7 of 10 | 10 of 10 |
| `prime`: started in other sessions, still doing | 5 | 2 of 2 | 2 of 2 |
| `prime`: questions for the director | 195 | 6 of 15, 8 partly | 10 of 15 |
| `asks`: `next: … the oldest answered` | 118 | 5 of 16, 3 partly | 7 of 16 |
| `close`: `filed from it, still open (N)` | 91 | 4 of 18, 5 partly | 18 of 18 |
| `start`: `docs: N linked` | 729 | 3 of 24, 9 partly | 2 of 24, 12 unclear |
| `start`: named with no edge between them | 127 | 3 of 18 | 6 of 18 |
| `add --from`: `is this a step of it?` | 165 | 3 of 22 | 2 of 22 |
| `close`/`add`: `this session: N filed, M closed` | 1,644 | not sampled | |

Counted mechanically over all sessions: after `start` named linked documents 713 times, a
`show --docs` or a Read of a document followed before the next `start` or `close` 198 times
(28%).

**What lands** is a line that names the next thing to do and is right: `needed it` is the best
line in the release.

**`is this a step of it?` is wrong more often than right.** It fired on a found defect, on an ask
to another repo, on the task that adopts an answered ask, on a question held for the director. In
22 sampled cases the new task was a step of the old one twice. It still fires when the new task
carries `--to` (§9). The question it should have asked is the one in §4.2: is the new task inside
the tree the old one belongs to.

**`start` says too much, in the wrong order.** The docs line fires on tasks the session filed a
minute earlier and on documents it has just read. The mentions block lists every live task whose
handoff or umbrella names this one; long lists were ignored outright. And both print *after* the
status line. Agents pipe tracker commands through `tail` or `head` in 99% of sessions, so
`start <id> | tail -1` now returns a mention row. One session ran `start` twice to find out
whether it had started; one lost a close confirmation the same way; and with `add`, the tally
line displaces the id the session needs for its next command.

**`asks next:` does not know what has been adopted.** It named the same answered ask two weeks
apart in a repo that had adopted it and was holding it open on purpose, and its "before taking
another" reads as an order when the director's opener named a different lane.

---

## 6. Mechanics

### 6.1 Reading one field

`show` is the most-used verb (90% of sessions that ran one) and the heaviest: in the adopters'
sessions 1,528 calls at a mean 6.1KB, 46% of everything tracker verbs printed. Sessions cut it
down by hand in nearly every call (`| head`, `| sed -n`, `| cut -c`). When they want one field
they go around it:

- 970 of 1,309 `q` calls have no join, aggregate or subquery; 321 are a by-id lookup of one
  field. 69 run inside a shell loop, one id per call.
- Shell tools read the store about three times a session, unchanged since 0.4: 159 greps for one
  frontmatter field, 255 `cat` or `sed` of a task file found by id glob, 195 `ls` of the store to
  find a file's name.
- A happy-path session took three tries to extract a handoff: `sed` over `show`, a wrong guess at
  the `--json` shape, a Python one-liner.

### 6.2 Rank

`seq` is an integer and the queue is ordered by it, so putting a task first means finding the
lowest number in use. Two repos keep a project-local script that finds a free `seq`. Sessions
query `seq` before filing, go negative to get ahead, and meet `--seq -40`, which the argument
parser rejects as a flag (`--seq=-40` works; §9). One session hit that five times in a row
because it was reading only the last line of the error. `lint --session` then reports the
collisions and `needs-behind`, and the session renumbers. "File tasks for all that stuff and make
sure it leads the next session" and "put them below any of the session stuff in flight" should
each be one flag.

### 6.3 Errors and lint

- **The last line of an error is boilerplate.** A usage error ends
  `For more information, try '--help'.` and the cause is three lines up. Read through `tail -1`,
  as most are, it says nothing. A schema error on a guessed column now carries a good hint, on
  its second line of four.
- **562 tracker error or refusal lines** in 12,706 commands: `add` 116 (batches), `q` 74, `show`
  73, `set` 56, `verify` 45. Guessed columns still lead the `q` errors (`answers` 21, `labels`
  15, `to` 10), and each now gets the right hint first time.
- **`lint --session` ends on the whole store's count.** Stores carry from 60 to 390 old warnings.
  The footer's `N warning(s) in all` sits beside the session's two or three findings, and agents
  filter the output with `grep -v` and `tail`, which can drop the finding that matters. Findings
  that are the session's own were acted on readily: 17 of the 76 "helped" records are
  `lint --session` catching a rank, an edge or a hold before the commit.
- **False positives.** `handoff-cites-closed` fired on an attachment path containing a closed
  task's id and on a deliberate pointer to a closed task's comment. `implicit-edge` fired on ids
  that appear only in a task's log after their edges were removed on purpose.

### 6.4 Filing

- **A held question cannot be filed in one step.** On v0.6.0 and at HEAD a batch carrying
  `director-question:` is accepted and the key is written onto an *open* task: `ready` offers the task, `blocked` and
  `lint` say nothing, `prime` does not lead with it and `reopen --answer` refuses it (§9). Filed
  as a defect: `mw-bajq8n8`. Sessions do reach for the one-step form: the adopter of §6.5 typed
  that key into batches twelve times.
- **A parent cannot be cleared.** `set --parent ""` and `--parent none` are refused as ids that
  do not exist; one session refiled an umbrella and dropped the original to get out `[85f0a6c9]`.
- **A filing cannot be taken back.** Told two just-filed tasks did not belong, an agent deleted
  the files with `rm` `[5c197846]`.
- **A verify cannot name its own task.** A check that reads the task's own file needs the id
  before the id exists. Sessions file with a placeholder and `set --verify` after; the
  coordinating repo does it in a shell loop over twelve asks at a time. `{id}` in a path is
  refused.
- **A verify cannot look next door.** A path into a sibling repo is refused, correctly, and the
  refusal offers no honest alternative. Cross-repo sweeps in the coordinating repo were closed
  with `--waive` and the proof in a comment; one session substituted `exists docs/meshwork`,
  which cannot fail.
- **`close` moves the file.** The task goes to `archive/`, and a `git add` of the old path aborts
  the commit. At least four sessions retried a commit for that reason.
- **`close` does not say what it ran.** He once stopped a session to ask whether its closes had
  just launched heavy binaries; it took a query over verify text and a process listing to answer
  `[7c3fa70d]`.
- **Dry-run ids.** `add --dry-run` prints an id the real run does not reuse. Two sessions chained
  commands on the previewed id and got task-not-found.

### 6.5 Reference pages

Agents read the skill's reference pages with `cat` and `sed` from the plugin's install path, in at
least six sessions. The page says to read a file first and the session finds it the only way it
can.

The skill and the binary can also disagree. One adopter pinned 0.6.0 and went back to 0.5.3 ten
minutes later, and ran that binary under the 0.6 skill for the rest of the period: eleven
sessions, left out of this study for that reason. The skill taught them `block --director` and
the batch keys; the binary refused `director-question:` twelve times and `cat:` four, and its
`lint` called the key unknown. Nothing told those sessions that the page they had loaded was
ahead of the binary they were running, and nothing in `prime` says which release the binary is.
Why the session-start hook left that pin behind was not looked into.

---

## 7. SQL, and where it helped

**SQL.** 314 sessions ran `q` (1,309 calls), 27 wrote a query with three or more features, and
the analysts recorded 87 distinct questions: 21 aggregates, 15 recursive walks, 13 text matches,
12 edge walks, 11 lookups, 9 reconciliations across repos. The ones that recur:

- **What does this program reach, and where does it stand?** The coordinating repo's question,
  rebuilt as a recursive query in four sessions. `portfolio strand` now answers it.
- **Why is nothing ready?** Five records in four sessions, all the same join: every live task
  with its unfinished `needs`. `why` takes one id. `ready` on an empty queue prints
  `nothing ready` and stops.
- **Which blocker frees the most, counting other stores?** And its twin: which needs on another
  repo have no ask.
- **Which categories and labels exist?** Asked before filing, three times.
- **Which live tasks cite this document?** Document links are not projected, so one session
  grepped task files for it.
- **Two traps.** `edges.resolved` reads as "the blocker is finished". It means the target id
  resolves to a task. Two sessions filtered `NOT e.resolved` to find unfinished blockers and got
  nothing; a third printed it as a satisfied mark. And a recursive query with a column list on
  its name fails with `No field named`; an agent reported recursion as unsupported and the
  director spent four prompts proving otherwise: "SO CAN YOU NOW MAKE WITH RECURSIVE WORK????"
  `[62cf3f66]`.

Of the views, `graph` and `facts` are used; `attention`, `hazard`, `flow`, `sessions`, `events`,
`spans` and `clock` were never queried beyond a probe.

**Where it helped (76 records).** `lint --session` 17, `reopen --answer` 9, `add`'s refusals 9,
`block --director` 8, `asks` 7, `prime` 6. The held-question round trip is the clearest win of
the release: a disruptive step was held until he said yes `[63310829]`; eleven questions were put
and recorded in one sitting `[c56a92e1]`. The coordinating repo's sessions ran smoothly on asks
themselves: answered asks were read, dry-run verified and closed one at a time. A good session on
0.6 reads: `asks` or `show`, `start` with its red check, the work, `close`, act on `needed it`,
comment, commit, handoff, with `lint --session` before the store commit.

---

## 8. Proposals

Each names what it costs to build: `[text]` an output line or message, `[flag]` a flag on an
existing verb, `[lint]`, `[skill]` a sentence, `[grammar]` the verify DSL. The CLI surface is
frozen, so every `[flag]` and `[grammar]` item is a change to DESIGN §6 and his to rule. None
adds a verb.

### 8.1 The director's words, three more forms

1. **Not now.** `reopen <id> --defer "<their words>"` `[flag]`: records the reply as a quoted
   comment, keeps the task blocked and takes the question out of `prime`'s lead. `prime` prints
   one count line (`2 questions the director deferred — blocked lists them`), and `blocked`
   shows each with the date and his words. A deferred question returns to the lead only by
   `block --director` again. (§3.2: 20 unanswered questions led 152 sessions.)
2. **An answer to a question nobody held.** `comment <id> --answer "<their words>" --asked
   "<the question>"` `[flag]`: the same quoted comment `reopen --answer` writes, on any task,
   open or closed, with no state change. (§3.1: three answers in four.) With it the store has
   one shape for his words, `search` finds every ruling, and a later session can check a
   question against what he already said (§3.4).
3. **The options travel with the question.** `block --director "<question>" --option "a: …"
   --option "b: …" --recommend a` `[flag]`. `prime` and `show` print them; `reopen --answer a`
   records the option's text beside the letter, and that it was a pick among the session's
   options. The skill says an option names its tradeoff and that the question says what a yes
   will do. (§3.1: one-character answers, a pick recorded as his words, "why were you pushing?")
4. **A thing to do, and his sign-off.** No new mechanism: `block --director` already holds a task
   on him. Its help, the line it prints, the skill and `prime`'s header say "questions and
   requests", and the skill gains a sentence: a tool, an install, a release or a permission only
   the director can supply is a `block --director`, never a skip `[text]` `[skill]`. The
   reference drops the verify that waits for a line the director writes: an act he reports done
   is `reopen --answer`, and the check is the `director answered` line that leaves (§3.3: four
   sessions, three of them him granting permission to type his own line).
5. **Say it at the block.** `block --reason` or `set --handoff` whose text says the work waits on
   the director prints the `--director` form in the same output `[text]`. Today the hint arrives
   later, from lint, and only if the session runs it. `director-gate-in-prose` gains a sentence
   (rewording the prose does not settle it) and reads bodies and comments too `[lint]`.
6. **Say when, and say when there is nothing.** `prime`'s header becomes `questions to put to the
   director in your first reply`; with none held it prints `nothing waits on the director`
   `[text]`. The skill says what to do when no reply comes: carry on, and restate each question
   in full in the closing message, never by pointing at earlier text `[skill]`.
7. **Whose line it is.** Two lint codes `[lint]`: a verify that greps the task's own file for a
   line the director is to write; a body or handoff that says the director ruled, picked or
   approved, on a task with no recorded answer.

### 8.2 Print less, and print the status last

8. **`show <id> --field <name>`** for `handoff`, `body`, `verify`, `docs`, `log`, `comments`,
   raw, and nothing else `[flag]`. (§6.1: 321 one-field `q` lookups, 159 greps, 255 raw reads.)
   Then bound the default: a body or handoff past forty lines is cut, with the `--field` command
   that prints the rest `[text]`. `show` is 46% of tracker output; this is the largest single
   saving available.
9. **The status line is the last line** of `start`, `close`, `add`, `drop` and `block` `[text]`,
   and for `add` the id is on it. Hints go above. (§5: 99% of sessions pipe through `tail` or
   `head`.) The same for errors: the cause is the last line, and the pointer to `--help` goes
   above it or goes away `[text]`.
10. **`lint --session` counts its own.** The footer reports the session's findings, and the
    store's backlog on a separate line that names the command to see it. Each finding says
    whether it blocks a handoff or is report-only `[text]`.
11. **`close` says what it ran.** `verify: run cargo test door_check — 41s` above the status line,
    the path the file moved to, and at the five-minute limit what to do about it `[text]`.

### 8.3 Quiet the hints that are wrong

12. **Replace `is this a step of it?`** `[text]`. It does not print when the new task carries
    `--to`, names a `--parent`, or the `--from` task is an ask. When the `--from` task sits under
    an umbrella and the new task does not, `add` prints where it landed: `outside <umbrella> —
    set <id> --parent <umbrella> if it belongs to it`. (§5: right 2 times in 22; §4.2: two
    follow-ups filed outside their program.)
13. **`start`** omits the docs line when this session filed the task or has run `show --docs` on
    it, and otherwise prints the linked paths inline so reading one takes no second command. Its
    mentions block drops mentions that come only from a handoff or an umbrella's body and stops
    at three with a count `[text]`. (§5: acted on 3 of 24 and 3 of 18.)
14. **`asks next:`** skips an answered ask a session has adopted and holds open. That needs a
    mark, and it should be decided with item 2 `[text]`.
15. **Measure the lines.** `scripts/survey/features.py report` prints how often each line fires
    and what follows. A line acted on less than one time in four after a release earns removal,
    and a new line is added with the count it is expected to move. The release added 2.6 tracker
    commands to every closed task, and nothing was watching that number.

### 8.4 Rank and structure

16. **Relative rank.** `--seq first`, `--seq last`, `--before <id>`, `--after <id>` on `add` and
    `set`, choosing a free integer `[flag]`; `--seq -40` parses. (§6.2.)
17. **`set --parent none`** clears a parent `[flag]`; `--relates`, `--needs` and `--label` take a
    comma list; `set` takes several ids for `--parent`, `--label` and `--seq`.
18. **Handing back has a name in the text.** `reopen --help` and the line `start` prints say
    "hand it back unfinished: `reopen <id>`"; `meshwork release` answers with that instead of a
    tip about `tree` `[text]`.
19. **Fix the batch-filed held question** (§6.4). A batch task carrying `director-question:` is
    filed blocked, as `block --director` would leave it.
20. **`add --dry-run` prints a placeholder**, not an id that looks minted `[text]`.

### 8.5 Verifies

21. **`{id}` in a verify path** expands to the new task's id at `add` and in a batch
    `[grammar]`. (§6.4: seen in six sessions, one a loop over twelve asks.)
22. **Checks that cannot tell.** A close on a bare `exists` prints one line: the file's content
    was not checked `[text]`. `lint` reports a verify made only of `lacks` leaves, which passes
    once words are deleted `[lint]`. (§4.2: the costliest incident in the study.)
23. **A read next door.** `exists|contains|lacks <repo>#<path>` for a registered sibling,
    read-only `[grammar]`. It touches the trust boundary and may belong on the rejection list.
    It is here because the alternatives sessions chose were a waiver and a check that cannot
    fail.

### 8.6 Across stores

24. **A need on another repo says it is not an ask.** `add --needs <repo>#<id>` and `dep add`
    onto another store's task, with no ask behind the edge, print `<repo> will not see this —
    file it as an ask (add --to <repo>) if they owe it`, and `lint` carries the same `[text]`
    `[lint]`. (§4.1.)
25. **The state of an ask, from the asking side.** `why` on an ask lists the tasks answering it
    in other stores and what blocks them; `add --to` and `asks` print `holds up: <ids>` or
    `holds up: nothing`; `tree` marks each ask child unanswered, being answered or answered
    `[text]`.
26. **An ask he marks urgent leads.** An ask reaches the answering repo's `next` after fourteen
    days. A mark the director sets on an ask puts it there at once `[flag]`. One record; listed
    because both "it says first and nobody sees it" incidents were his priority not crossing a
    store.
27. **The prune says what it did.** The line `portfolio ready`, `next` and `seq` print when they
    drop finished entries says the rewrite is intended and to commit it, and goes to stdout. A
    read of an order file that has uncommitted changes leaves it alone and says so `[text]`.
    The pruning itself is his ruling and stays.
28. **`ready` on an empty queue** prints what `why` would, for the whole store: each blocker with
    the number of tasks it frees, most first `[text]`. (§7.)
29. **`q --help` says what `edges.resolved` means**, a `needs` edge gains `dst_status`, and a
    missing-field error inside a recursive query hints at naming the column in the anchor
    `[text]`.

### 8.7 Sentences for the skill

30. On the root page, beside the asks line: when another repo's tool, rule or gate stops you,
    file the `to:` ask before any workaround; a defect you see in a sibling is an ask whether or
    not it blocks you; neither needs his permission.
31. Before a close: every gap the work, the handoff or the report names gets a task first. A
    close is the verify and the body; a gate the verify does not name is not a reason to hold
    it.
32. When the opening prompt names a focus, re-run `prime` with the scope before picking. (165 of
    289 openers carry a focus; 26 sessions scoped `prime`.)
33. Speaking to the director, name a task by what it does, with the id in parentheses: "dude i
    have no idea what [id] is" `[90b3354c]`.
34. A task filed in error is dropped with a reason, never deleted.
35. The context rule, one clause longer: late in a long session a large task, or a deliverable
    just overturned, is handed off with a handoff, not started. When unsure whether there is
    room, start the small one.

### 8.8 Considered and set aside

- **Several ids on `close`.** Wrap-ups loop `close --approve` and would like it. Bulk closing was
  an integrity problem on 0.5 and a single-id `close` is part of why it is not one now.
- **Telling a session its context.** By ruling, nothing measures it. The told rule took wrap-up
  prompts from 28% to 5%; item 35 is the wording, not a meter.
- **Detecting an unfiled ask or an unfiled gap.** The tracker cannot see what was never typed
  into it. Items 30 and 31 are sentences because nothing else reaches the moment.
- **Value and effort fields on a task, weights per repo.** Asked for by the ranking incident of
  §4.2. That is the rubric question `SPIKE-prioritization-rubric.md` holds, and this study adds
  evidence to it, not a second proposal.
- **Excluding a subtree from a scope** (`--not-under`). One calm record.
- **A store-level handoff slot.** Sessions park the session's handoff on whichever task leads
  the queue, sometimes an unrelated one. That is the design: the handoff belongs to the next
  task.
- **A place for standing rules.** One record of a recurring duty on an umbrella that reaches the
  session only through memory ("WHY DO I HAVE TO KEEP TELLING YOU THIS EVERY SESSION????") is
  what the standing-rules task already in the backlog is for.

### 8.9 What to do first

1. Items 1, 2 and 4: the three forms, and his sign-off. Answers are the largest class of what he
   types and the only one that grew.
2. Items 8 and 9: `show --field` with a bounded default, and the status last. One saves the most
   bytes; the other makes every other line readable through `tail`.
3. Item 24: a need the owing repo cannot see is work that does not happen.
4. Items 12 and 13: two hints that are wrong more than right.
5. Item 16: relative rank.
6. Item 19: the defect.

---

## 9. Reproduced against the current binary

Each behaviour a finding rests on, run on 2026-12-24 in a scratch store against a build of HEAD.

| | at HEAD |
|---|---|
| `set <id> --seq -40` | refused: `unexpected argument '-4' found`; `--seq=-40` works |
| `set <id> --parent ""`, `--parent none` | refused: `parent target … does not exist in this store` |
| `start` on a task with linked docs and a mention | the status line prints first; `docs:` and `named with no edge between them` after it |
| `start` on an already-green verify | starts, with `warning: red-check: … is already green` |
| `add --from <doing task> --to <repo>` | prints `is this a step of it?`; the tally line is last |
| `block <id> --reason "waits on the director …"` | accepted, no hint; `lint --session` then reports `director-gate-in-prose` |
| `reopen <id> --answer …` on a task holding no question | refused: `it holds no question for the director` |
| `reopen <id> --answer "not now"` on a held question | `blocked→open — director answered`; the task is in `ready` |
| `comment <id> --answer …` | no such flag |
| `close <id>` | prints the transition, `filed from it`, the tally; not the command it ran, its duration or the new path |
| `close --waive` on a held question | closes, and says `the question held for the director went unanswered` |
| `close <a> <b>`, `dep add a needs b`, `release <id>`, `show <id> --field …` | usage errors ending `For more information, try '--help'.` |
| `add --verify 'contains docs/meshwork/{id}.md …'` | refused: `bad path token` |
| `add --verify 'exists ../other/file'` | refused: `path may not traverse up` |
| a batch task with `director-question:` | filed `open`; `ready` lists it, `blocked` and `lint` are silent, `reopen --answer` refuses it; the v0.6.0 binary does the same |
| `q "SELECT answers FROM tasks"`, `to`, `labels` | each refused with the right hint on the second line |
| `lint --session` | footer: `N finding(s) for the M task(s) this session touched — … warning(s) in all` |
| `ready` with everything blocked | `nothing ready` |

Already at HEAD since the release: `portfolio strand`, and a store's own reads counting what
other stores wait on. Read from DESIGN and not re-run: the prune's report on stderr. Not
reproduced, reported as seen: the recursive-query column list and the two lint false positives
of §6.3.

---

## 10. Method, and how to run it again

The pipeline is `scripts/survey/`; its README has the commands and `BRIEF.md` is what each
analyst read. For this study:

    python3 -I scripts/survey/union.py <dir> <archive>/projects ~/.claude/projects
    python3 -I scripts/survey/index.py --era v0.6
    python3 -I scripts/survey/telemetry.py build && python3 -I scripts/survey/telemetry.py report
    python3 -I scripts/survey/features.py build
    python3 -I scripts/survey/features.py report        # §2, §5
    python3 -I scripts/survey/features.py questions     # §3.2
    python3 -I scripts/survey/batch.py batches 8 1 every
    python3 -I scripts/survey/features.py batches 2
    python3 -I scripts/survey/aggregate.py counts       # §1
    python3 -I scripts/survey/drill.py errs|shell|timing; python3 -I scripts/survey/names.py
    python3 -I scripts/survey/sql.py summary; python3 -I scripts/survey/cohort.py

Seventeen analysts on a smaller model: twelve on friction (thirteen to seventeen sessions each,
every later prompt), two on SQL, one on the happy path, two on the hints. The coordinating repo's
sessions were cut into their own batches. The analysts' records were checked for project names
and foreign ids with `aggregate.py leak`, as was this document.

**Limits.** Seventeen days. One reader per session and no second coder. The split of the 90
answers into held and prose routes is read from the analysts' descriptions, not counted from the
transcripts. "Acted on" in §5 is a judgment over 24 sessions chosen for seeing many hints, none
of them the coordinating repo's; the mechanical count beside it covers all sessions but only one
hint. The hints analysts could not see reads of documents that did not go through the tracker, so
the docs line may be followed more often than they recorded; the mechanical 28% counts those
reads. The `show` figures of §6.1 are from the adopters' sessions as
`FIELD-STUDY-adoption-by-version.md` counts them. Sessions still running when the index was built
are left out, the one that wrote this among them.
