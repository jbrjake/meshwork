# PROPOSAL — citation pins: a link to a clause pins itself

**Status: proposal, unruled and unscheduled.** The director, 2026-12-05: *"put together a design
doc on this, but we're not going to move forward right now."* Nothing here is built, filed or
ruled. §9 lists the rulings it would need; §10 names two defects that stand whether or not it is
ever taken up.

The question, in the director's words: *"i like the concept and the mechanics of it, but i feel
like 'cover' is too specific. we should be able to pin tasks that don't implement a spec, but
just rely on it some way. more like 'cite' than 'cover'."* And: *"does it make sense to just
extend spec pinning to all links to other documents, pinning whenever the slug line format
appears in the path? so a user/agent doesn't need to explicitly call 'cover', if they reference a
doc with a slug, they'll get pinning for free."* And on why it matters: *"there aren't many uses
in the field because it's not very discoverable, that's part of what i'm trying to fix."*

Measured 2026-12-05 on the 19 stores beside this checkout (6,193 tasks, 1,037 live) and on the
transcript archive (1,757 sessions that ran a verb). Every number regenerates from
`scripts/pins/`, whose README is the method:

```
python3 -I scripts/pins/links.py                              # §2.1, §2.2, §6.2
python3 -I scripts/pins/repins.py                             # §2.4
CLAUDE_PROJECTS=<transcript root> python3 -I scripts/pins/verbs.py    # §2.3, §2.4
python3 -I scripts/pins/probe.py target/release/meshwork <scratch>    # §2.5, §2.6
```

Stores are letters, most pins first, as the scripts print them. A and B are working stores; C and
D are the notes demo's.

## 0. The answer in six lines

1. **It makes sense, and the stores say why.** 58 `docs:` links on live tasks already land on an
   anchored clause. 18 are pinned by their task; 40 are not, and by title those are the tasks
   that rely on a clause without building it. "Cover" is read literally.
2. **The two keys already say the same thing twice.** 285 of 294 pins sit on a task that also
   links the same document in `docs:`. The proposal has the tool write the second entry.
3. **It works with what exists**, given three things: `docs:` learns to name a clause by its id
   (it cannot today), the hash lives in a list beside `docs:` (inside it, older binaries refuse
   the file), and the writing verbs mint it.
4. **The cost is keeping pins, not making them.** Store A minted 241 pins and has repinned them
   1,039 times; 47 of 78 repin commands in the transcripts are shell loops. Free pins triple the
   pinned links on live tasks. The design spends most of its weight there (§5).
5. **Discoverability has a second half this does not reach.** A free pin needs an anchor to land
   on, and four documents in nineteen stores carry one (§6).
6. **One ruling decides the shape**: whether the tool must keep answering *which clauses does no
   task implement*. This design assumes yes, keeps `cover` as that claim, and adds the citation
   beside it. The other answer is §8's alternative A.

## 1. What exists

A spec document opts in one clause at a time by ending a heading with `{#sp-<slug>}`. The clause
is the section under that heading; its hash is the SHA-256 of its text without the heading line
(FORMAT.md *Clause pins*). A task refers to it two ways, and the two do not know each other:

| | `docs:` link | `covers:` pin |
|---|---|---|
| written by | `add --docs`, `set --docs`, `add --batch`, by hand | `cover <task> <ref>` only; a hand-written one is `covers-malformed` |
| spelling | `path#<heading slug>` or `repo#path#<slug>` | `path#sp-<slug>` or `repo#path#sp-<slug>` |
| resolved by | `src/docs.rs`, two slug rules, prefix at a `-` boundary | `src/spec.rs`, the anchor id |
| survives a retitled heading | no: `anchor-missing` | yes |
| gives | the excerpt under `show --docs` | drift: `spec-drift` in `lint`, the *spec moved under N* line in `prime`, five rows of `spec audit` |
| says | where to read | "I implement this clause as it read when I said so" |

Three things are fused in the right-hand column: a **pointer** (which clause), a **pin** (its
hash when read), and a **claim** (this task implements it). Drift needs the first two. Only two of
the audit's five rows, *unclaimed* and *orphaned*, need the third. The left-hand column is a
pointer alone, in a spelling that breaks when the heading is retitled.

The second spelling was deliberate. R-F item F.4 (`docs/archive/PLAN-proposals-implementation.md` §3, ruled
2026-09-20) refused to make clause refs ride the `docs:` slug rules: *"A clause pin must survive a
heading edit, which a slug does not."* Nothing here reopens that. §4.1 goes the other way: it lets
`docs:` carry the clause spelling.

## 2. What the field shows

### 2.1 Pins are rare, and where they exist they duplicate a link

| | |
|---|---|
| stores | 19, of which 4 carry a pin |
| tasks carrying `docs:` | 5,271 of 6,193 (85%), 6,262 links |
| pins | 294, on 175 tasks, 13 of them live |
| pins whose task also links the same document in `docs:` | 285 of 294 |
| linked documents carrying a clause anchor | 4 |

| store | tasks | live | pins | live tasks with pins |
|---|---|---|---|---|
| A | 261 | 52 | 241 | 12 |
| B | 144 | 17 | 46 | 1 |
| C | 12 | 2 | 5 | 0 |
| D | 12 | 3 | 2 | 0 |

`docs:` is where links already live: the skill's filing rule is that every task carries one. The
pin is the entry sessions add by hand afterwards, to the same document, 97% of the time.

### 2.2 Most links that reach a clause are not pinned

469 `docs:` links point into the four anchored documents:

| the link lands | all | on live tasks |
|---|---|---|
| on a clause, and its task pins that clause | 240 | 18 |
| on a clause, and its task does not | 212 | 40 |
| outside any clause | 16 | 1 |
| on a heading that holds clauses | 1 | 1 |
| inside a clause, on a sub-heading | 0 | 0 |
| spelled as a clause id (`#sp-…`) | 0 | 0 |

Read by title in session (no script prints titles): the pinned live tasks are build orders for
what the clause describes, and the unpinned ones are fixes, investigations and holds that the
clause governs. Sessions apply `cover` in its literal sense. The motivating failure of
`docs/archive/PROPOSAL-spec-traceability.md` was the other kind: *"Ten-plus tasks across three repos cite"* a
document as seed material, and nothing flagged them when it changed.

### 2.3 Where pinning was found, it is used hard

| verb | sessions | store A, of 101 | store B, of 57 |
|---|---|---|---|
| `cover` | 71 | 51 | 17 |
| `cover --repin` | 56 | 43 | 13 |
| `spec audit` | 70 | 55 | 13 |
| `spec list` | 28 | 15 | 12 |
| `q` over `covers` | 1 | 1 | 0 |

Half the sessions of the store with the most pins run the audit. In the 15 stores with no pin,
3 sessions ever ran `cover`. The gap is finding the feature, which is the director's reading. The
skill's map routes to `references/spec.md` on the row *"A task implements a paragraph of a spec"*:
the same word, at the one place a session could learn the verb.

### 2.4 Pins are repinned four times as often as they are minted

| store | pinned tasks | minted | repins | of which changed nothing | days with a repin | busiest day, log lines | most on one task | commits to its pinned documents |
|---|---|---|---|---|---|---|---|---|
| A | 141 | 241 | 1,039 | 325 | 20 | 430 | 80 | 107 |
| B | 29 | 46 | 48 | 6 | 7 | 71 | 16 | 58 |
| C | 3 | 5 | 1 | 0 | 1 | 6 | 3 | 2 |
| D | 2 | 2 | 2 | 0 | 1 | 4 | 2 | 0 |

In the transcripts, 78 commands carry a repin and 47 of them run it inside a `for`, `while` or
`xargs` loop; 33 repin calls take an argument from a shell variable.

Specs are living documents. Each edit to a pinned clause puts every live task that pins it into
drift, and the acknowledgement the design intended (a person re-reads the clause, then repins) is
in practice a sweep. 331 of 1,090 repins changed no hash and wrote a log line anyway (§10).

### 2.5 What a built binary does with the shapes this weighs

In a scratch store whose `docs/SPEC.md` carries `## Spill batches {#sp-spill-batch}`:

| shape | the release build says |
|---|---|
| `--docs docs/SPEC.md#sp-spill-batch` | `anchor not found: #sp-spill-batch — nearest heading: #spill-batches-sp-spill-batch (show --docs will dead-end)` |
| `--docs docs/SPEC.md#spill-batches-sp-spill-batch` | resolves |
| `--docs docs/SPEC.md#§-spill-batches` | resolves |
| a task carrying an unknown key `cites:` | ``warning[unknown-key] <id>: unknown frontmatter key `cites` ``; the task reads, `show` and `lint` exit 0 |
| a `docs:` item written as `{ref, sha}` | `INVALID — docs[0]: invalid type: map, expected a string`; `show` and `lint` exit 1 |

So a `docs:` link cannot name a clause by its id today; the only spelling that reaches a clause is
the heading's slug, with the anchor's text slugged onto its tail. And a hash cannot ride inside
`docs:` without every released binary refusing the file.

### 2.6 What resolving a pin costs

`q "SELECT count(*) FROM tasks"` on a copy of store A, release build, n=9:

| | median |
|---|---|
| its 2 pinned documents present (180KB and 22KB), 241 of 241 pins resolve | 52.5 ms |
| the documents removed, 0 resolve | 19.7 ms |
| difference | 32.8 ms, 0.136 ms a pin |

The query never touches `covers`. The table is built for every query session
(`src/tables.rs`, `covers_batch`), and each pin's `resolved` cell reads its document from disk,
scans every heading and hashes every clause in it (`src/spec.rs`, `resolve`). Two documents are
read 241 times. `lint` and `prime` take the same path for live tasks' pins only.

## 3. The model

Keep the three things apart:

- A **clause link** is a `docs:` link whose fragment is a clause id. It is the pointer, and it is
  the only thing a person or an agent writes.
- A **pin** is that ref plus the hash of the clause as it read when the tool wrote the pin. It is
  bookkeeping on a pointer, and says nothing about why the task points there.
- A **claim** is `covers:`, written by `cover`: this task implements the clause.

A clause link the task does not cover is a **citation**: pinned, drift-checked, and counted by
nothing that asks who implements a clause. The anchor stays the opt-in. A link to a section with
no anchor, or to a whole file, is never pinned (§8, alternative B).

## 4. The design

### 4.1 `docs:` may name a clause by its id

`path#sp-<slug>` and `repo#path#sp-<slug>` become legal `docs:` links: the clause-ref spelling
FORMAT.md already defines, in the key every task already carries. A fragment that is an anchor id
(`spec::is_anchor_id`) resolves through `src/spec.rs`, by id. If no heading carries the id the
fragment falls back to the slug rules, so every link that resolves today still does. The excerpt
is the clause with its heading line, as for any anchored link.

This does not undo F.4. Clause refs still never ride slug rules; `docs:` gains the clause
resolver for one fragment shape. MW-T2 (*"a clause ref uses its own syntax, distinct from a
`docs:` ref"*) keeps its substance, a pointer that survives a heading edit, and its wording would
need the director's hand: the syntax stays distinct, the key no longer is.

### 4.2 Which links pin

A link pins when its fragment is a clause id. Whether a link is pinned is then readable from the
task file alone, a retitled heading cannot quietly unpin it, and a `docs:` link, a `cites:` ref
and a `covers:` ref for one clause are the same string.

A link that reaches an anchored heading through its slug is the same pointer in the fragile
spelling: all 452 of §2.2. The writing verbs store the id spelling and say so on a line of their
own; `lint` reports a hand-written one on a live task and `lint --fix` rewrites it. The precedent
is the `../<repo>/…` link, which `lint --fix` already rewrites to `<repo>#…`
(`docs::crossrepo_rewrite`).

### 4.3 Where the hash lives

A new frontmatter key, `cites:`, a list of `{ref, sha}` with `covers:`'s shape and rules: written
by the tool, never by hand, the hash 64 lowercase hex. One entry for each clause link the task
does not cover.

| placement | why not |
|---|---|
| inside the `docs:` item, as a map | every released binary reads the task as invalid (§2.5); projects pin different releases, and a portfolio read unions their stores |
| on the link, as `…#sp-x@<sha>` | one string, but 64 hex characters in the list people read and type, and a hash a hand can paste |
| in `covers:` | then a citation and a claim are the same row, which is alternative A, not a storage choice |
| nowhere: derive it from git | MW-T6: a pin detects drift in a corpus no version control tracks |

An unknown key warns and never fails (FORMAT.md *Strictness*; §2.5), so a store written by a
binary that knows `cites:` reads on one that does not.

Two invariants, checked by `lint` on live tasks:

1. Every clause link in `docs:` has exactly one pin, in `cites:` or in `covers:`.
2. Every `cites:` entry has its clause link in `docs:`.

### 4.4 When a pin is minted

| the link arrives through | what happens |
|---|---|
| `add --docs`, a `docs:` list in an `add --batch` document, `set --docs <link>` | the verb reads the target, as `add` already does to warn of a dead end, hashes the clause and writes the `cites:` entry in the same write. The log gains `cite <ref> @<sha12>` |
| `set --docs <old> <new>` | the pin for `<old>` goes, the pin for `<new>` is minted |
| a hand edit, or a merge | no pin. `lint` reports `cite-unpinned` on a live task; `lint --fix` mints it |
| a `docs:` link removed by hand | `lint` reports the `cites:` entry as `cite-unlinked`; `lint --fix` drops it |
| a clause that does not resolve (no such anchor, sibling not checked out) | no pin; the link is reported as today |

Minting inside the verb is the honest moment: the author has just read the text to write the
task. A pin minted by `lint --fix` records the clause as it read at the fix, and a change between
the hand edit and the fix is missed. That window is the price of letting hand-written links pin
at all (§9, R4).

A `cites:` entry the tool did not write is `cites-malformed`, by the same shape test as
`covers-malformed`.

### 4.5 `cover` beside it

`cover` keeps its meaning, its output and its key. Run on a clause the task cites, it moves the
entry from `cites:` to `covers:`, hashed as the clause reads now. A task that covers a clause
needs no `cites:` entry for it. The 294 existing pins stay where they are.

### 4.6 Drift

`spec-drift` fires on a live task whose pin, in either list, hashes differently now; the finding
says which list. `prime`'s line counts tasks with either. A terminal task's pins are history, as
now, and a reopened task's drift fires again.

### 4.7 `spec list` and `spec audit`

| row | reads | change |
|---|---|---|
| unclaimed | `covers:` | none; beside the count, how many of them a live task cites |
| orphaned | `covers:` | none |
| stale | both | a citation's row says so, on a line shape of its own |
| re-open candidates | `covers:` | none: a done task that cited a clause is not a candidate to reopen |
| dangling | both | as stale |

*Unclaimed but cited* is the row this adds: clauses that live work leans on and no task says it
implements. `spec list` names, for each clause, who covers it and who cites it.

The README replays an audit (gate §9), so every line it shows keeps its bytes: a claim's rows
print as they do, and a citation's on lines the transcript does not carry.

### 4.8 The projection

A `cites` table with `covers`'s columns: `gid, ref, sha, resolved, id`. It is additive to
FORMAT.md §Views, with no format bump, as the views were (DESIGN §15.13).

### 4.9 One read of a document for each process

Clause parsing is cached for the life of the process, keyed by the document: a resolver that
`lint`, `prime`, the tables and `spec audit` share. Store A's 241 resolves become two reads. This
is owed before anything else here (§10), and it is what makes tripling the pin count free at read
time: the cost follows distinct documents, not pins.

A fixture store with a few hundred pins over a handful of documents, a row for it in
`bench-baseline.json` and an e2e test over it would hold the cache in place. `prime`'s 100 ms gate
is unchanged.

## 5. Keeping pins

Pinning every clause link takes the pinned links on live tasks from 18 to 58 on today's stores,
and further once linking is all it takes. Every edit to a cited clause then asks for an acknowledgement on
every live task that cites it. §2.4 says what that becomes when the acknowledgement is one task at
a time and shows nothing: a loop. Four changes, in the order they pay:

**5.1 A repin that changes nothing writes nothing.** No file write, no log line; the verb says
the pin is already at this hash. 30% of the repins in the field would not have been written.

**5.2 Drift shows what changed.** A hash says that a clause moved. For one implementer re-reading
one clause that is enough; for a clause thirty tasks cite, it is thirty re-reads to find one
changed sentence. When the document is in git, the pinned reading is usually in its history:
walk `git log -- <doc>` newest first, hash the clause at each revision, stop at the first that
equals the pin, and print the difference between that text and the clause as it reads now. The
walk is capped, runs only where a person asked to look (`show <task> --docs`, under the drifted
link), and never in `prime` or `lint`. When the document is untracked, or the pin was taken from
text that was never committed, the two hashes print as they do now. MW-T6 stands: detecting
drift never needs version control, and the difference is the part MW-T6 leaves to it.

**5.3 A citation is acknowledged for each clause; a claim for each task.** This is where keeping
the claim apart pays for itself. A drifted claim asks whether one task's work still conforms,
which is a judgment about that task. A drifted citation asks whether what the tasks relied on
still holds, which is usually one reading with one answer. So a claim keeps `cover <task> <ref>
--repin`, and citations of one clause can be acknowledged together: one read, every citing live
task named with its title, one log line on each. That is new CLI surface, and §6 of DESIGN is
frozen (§9, R6).

**5.4 The audit groups stale rows by clause.** One clause, its difference once, then the tasks
under it.

## 6. Discoverability

### 6.1 The task side is solved by construction

The link is the act. Every filing already writes `docs:`, the skill's root already teaches
`--docs <path>#<anchor>`, and nothing remains to find. The skill needs one clause on that line
(a link ending `#sp-<slug>` is pinned; the task is told when that text changes), and the map row's
trigger moves off the word *implements*.

### 6.2 The document side is not

A free pin needs an anchor to land on. Four documents carry one. In the other fifteen stores this
design changes nothing until someone ends a heading with `{#sp-…}`, and nothing tells them to.
Two nudges, both at a moment the author is already looking:

- **At the link.** `add --docs` or `set --docs` to a heading with no anchor, in a document that
  carries anchors elsewhere, prints one line: this heading has no clause id, and what ending it
  with one gives. Silent for a document with no anchors at all, where the author has not opted in.
- **At the hot section.** `lint` already resolves every live `docs:` link. A section with no
  anchor that several live tasks link is the one worth pinning, and `lint` can say so once,
  naming the count:

  | live tasks linking one un-anchored section | sections, all stores |
  |---|---|
  | 2 or more | 67 |
  | 3 or more | 32 |
  | 5 or more | 8 |
  | 10 or more | 2 |

  At a floor of five that is eight findings across nineteen stores.

The tool never writes an anchor into a document. A spec's headings are its author's.

### 6.3 Anchors are headings, and most citable things are not

`docs/archive/PROPOSAL-spec-traceability.md` asked for *"a stable ID on a heading or block"*; the heading was
built. This repository's own normative units are bullets (`- **MW-T1 (MUST)** …`) and its rulings
are paragraphs, and its store carries no pin. A relation called *cite* makes the limit matter
more, because what a task cites is more often a requirement or a ruling than a section. Block
anchors are outside this design and are its nearest neighbour.

## 7. What it breaks, and what it changes

**On disk, nothing.** No existing key changes type or meaning. `covers:` entries stay. Nothing is
rewritten until `lint --fix` runs on a binary that knows the design; then, on live tasks only,
slug-spelled clause links take the id spelling (58 today) and those not covered gain a `cites:`
entry (40).

**On an older binary reading a newer store:**

| the newer store carries | the older binary |
|---|---|
| a `cites:` key | warns `unknown-key`, once for each task; reads the task |
| a `docs:` link spelled `#sp-…` | warns `anchor-missing` on a live task; `show --docs` dead-ends on that link |

Neither invalidates a file. The second is a regression in what an older binary can show, for as
long as a store is read by one: a portfolio read from a project pinned behind, or a session whose
upgrade fetch failed. R3 weighs it.

**What would change, by file:**

| | |
|---|---|
| `FORMAT.md` | `docs:` admits a clause ref; a `cites` key and table; *Clause pins* says a pin may be a citation or a claim |
| `docs/REQUIREMENTS-meshwork.md` §T | MW-T2's wording; new requirements for the citation, its minting and its lint |
| `docs/DESIGN-meshwork.md` §6 | the rows for `add`, `set`, `cover`, `spec`, `lint`; a new row only if R6 is ruled in |
| `src/docs.rs`, `src/spec.rs` | the id fragment in `docs:`; the shared resolver |
| `src/cli/add.rs`, `add_batch.rs`, `set.rs`, `cover.rs`, `lint_fix.rs`, `spec.rs`, `show.rs` | minting, the move from citation to claim, the fixes, the audit rows, the diff |
| `src/lint_covers.rs` | both lists; `cite-unpinned`, `cite-unlinked`, `cites-malformed` |
| `.claude/skills/meshwork/` | the root's filing line, the map row, `references/spec.md`, `references/lint.md` |
| `README.md` | the director's; its `cover` and `spec audit` transcripts replay unchanged |

**What it does not touch:** `close` reads no pin now and would read none. Body prose is never
parsed for links. No hook, no network, no write outside the store's own task files.

## 8. Alternatives weighed

**A. One relation: rename `cover` to `cite`, and every pin is a citation.** The simplest model,
and the README already speaks it (*"A task that cites the paragraph of a specification it
implements"*). Its costs:

- *Unclaimed* becomes *uncited*: a clause one bug-fix task cites reads as handled. *Re-open
  candidates* becomes every done task that ever cited a moved clause.
- The 294 pins in the stores were written as claims; merged with citations, which were claims is
  recoverable only from git.
- A rename across the frozen CLI surface, FORMAT.md's key and table, the lint codes, the skill and
  its grants, and the README's replayed transcripts, with `covers:` read from older stores for as
  long as one exists.
- §5.3 loses its footing: with one relation there is no principled line between the pins that are
  acknowledged one task at a time and those acknowledged together.

What A has that this design does not is one word. The field cannot yet say whether the claim is
worth its key: the audit runs in half of store A's sessions, and nothing recorded shows whether
they read its coverage rows or its drift rows. A stays open after this design ships, and this
design does not after A.

**B. Pin every link, anchored or not.** Fully free, and it would reach the fifteen stores §6.2
does not. 6,262 links, most of them into plans, designs and instruction files that change with
most commits; a slug-resolved section has no stable identity, so a retitle is at once a dangling
pin and a drift. The signal would not survive the volume. The anchor is the author saying *this
text is settled enough to hold a task to*, and that judgment is the feature.

**C. Resolve through any spelling, rewrite nothing.** A link pins when its fragment resolves to an
anchored heading, however spelled. No regression on older binaries. But whether a link is pinned
then depends on a document's current headings, a retitle breaks the link and leaves a pin with no
pointer, and the three refs to one clause are three strings.

**D. Parse task bodies for clause refs.** 2 of 6,193 tasks name a clause ref in prose and nowhere
else. `docs:` is where links are.

**E. Call it a pin.** The noun is FORMAT.md's, but in this repository *the pin* is
`.meshwork-version`, the release a project holds its binary to. *Cite* collides with nothing.

## 9. Rulings this needs

All are the director's. The lean is this document's, and none is acted on.

| | question | lean |
|---|---|---|
| R1 | Must the tool keep answering which clauses no task implements? Yes is this design; no is alternative A | yes, until the field shows the coverage rows unread |
| R2 | The word for the uncovered pin: `cites:`, `cite-*` | *cite* |
| R3 | One canonical spelling with `lint --fix` rewriting to it (§4.2), or any spelling that resolves (alternative C) | canonical, accepting the older-binary warning of §7 |
| R4 | May `lint --fix` mint a pin for a hand-written link, recording the clause as it reads at the fix? | yes, and the log line's stamp is the record of when |
| R5 | MW-T2's wording, now that `docs:` may hold a clause ref | reword; the substance holds |
| R6 | A way to acknowledge one clause for every live task that cites it (§5.3): new surface in a frozen §6 | in, for citations only; claims stay one task at a time |
| R7 | The difference since the pin, under `show --docs`, read from git when git has it (§5.2) | in |
| R8 | The two document-side nudges of §6.2, and the floor for the second | the first in; the second at five |

## 10. Two defects, whatever is ruled

Both are at HEAD and on the release, and neither is filed.

1. **Pin resolution reads its document once for each pin.** `spec::resolve` reads the file, scans
   its headings and hashes every clause in it, for each pin, in `tables::covers_batch` (every
   query session, whether or not the query names `covers`), in `spec::moved_under` (`prime`) and in
   `lint_covers::check`. Measured: 32.8 ms on every `q` in a store with 241 pins over 2 documents
   (§2.6). The fix is §4.9.
2. **A repin that changes nothing writes a log line.** `cover <task> <ref> --repin` at an
   unchanged hash, and `cover <task> --repin` over pins that have not moved, rewrite the entry and
   append `cover <ref> @<sha12>` each time (`src/cli/cover.rs`). 331 of the 1,090 repins in the
   stores are such lines; one task carries 80 `cover` lines. The fix is §5.1.

## 11. If it is taken up

Not scheduled. The order the pieces would want, each usable without the next:

1. The two defects of §10.
2. `docs:` names a clause by id (§4.1), with the `lint --fix` rewrite (§4.2). On its own this
   gives links that survive a retitle and one string for one clause.
3. R1 and R2, then `cites:`: minting, the lint codes, drift over both lists, the audit rows, the
   table (§4.3–§4.8).
4. Keeping: the difference under `show --docs`, the acknowledgement for each clause, the audit
   grouped by clause (§5.2–§5.4).
5. The skill's lines and the two nudges (§6).
