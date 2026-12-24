# PROPOSAL — one read of a program

**Status: ruled in on 2026-12-24.** The director: *"go for it, program read as verb. both as
seeds. but document the sql it uses."* He named the read `portfolio strand` the same day, so
what this document calls a program is a strand, and ruled that it does not mark what
`sequence.md` does not place. REQUIREMENTS §3 and MW-M8 hold the rulings, DESIGN §9 the design.
It answered part 3 of portfolio's ask `po-yjxepa2`, which left the shape to meshwork.

The question, twice in two days, was where a program stands: what is left in which stores, which
umbrellas are open, and what ready task holds the rest up. A program is work that crosses stores
under one aim. On 2026-12-15, by the ask's count, answering it took 21 `portfolio q` calls,
four of them refused. The director then: *"It is absurd for you to not be able to readily answer
something like this with meshwork."*

Measured 2026-12-24 on the portfolio union, 7,994 tasks in 18 stores, with one program's root
task and its seven labels as seeds. Every number regenerates from `scripts/program/`, whose
README is the method. Stores are letters, as the scripts print them.

```
python3 -I scripts/program/reach.py <seed>...     # §2
python3 -I scripts/program/read.py <seed>...      # §3
python3 -I scripts/program/recipe.py <repo#id>    # §4
```

## 0. The answer in five lines

1. **The read is small.** Four tables answer the question in 29 lines and 2,278 bytes from one
   root, 37 lines and 3,017 bytes from the labels (§3).
2. **The scope needs both kinds of seed.** From the root, the edges reach 71 live tasks. From
   the labels the same rule gives 137, and 2 tasks the root reaches carry no label (§2).
3. **One rule for reaching is enough**: everything under a member, and every live task a member
   needs, in any store. Wider rules add tasks no member waits on (§2).
4. **A session can write it today**, as four SQL calls of 2,848 bytes, if it recurses with
   `UNION`. With `UNION ALL` the walk repeats a task once per path to it and wants a depth cap
   nobody knows (§4).
5. **Recommended: a verb.** One call of about 60 bytes for the same answer, with the scope rule
   written once in the binary. The recipe is the fallback if the surface stays shut (§5).

## 1. What a session has today

| Read | What it gives | What it lacks for this question |
|---|---|---|
| `ready --under <id>` | the ready tasks under one task | stops at the store's own children; the program's other stores hang off `needs`, not `parent` |
| `tree <id>`, `why <id>` | what sits under a task; why it is not ready | one store each |
| `portfolio ready` | every store's ready tasks | no scope; prunes `sequence.md` on every run, so it is no pure read |
| `portfolio stats` | the pulse per store | no scope below a store |
| `portfolio q` | anything, as SQL | the session writes the scope and every table (§4) |

## 2. The scope

A scope is reached from seeds. Every rule below takes the seeds and everything under them by
`parent`. They differ in which `needs` they follow and what comes with the task a need reached.

From the one root:

| Rule | Tasks | Live | Stores |
|---|---|---|---|
| 1. under the root by `parent` | 11 | 8 | 1 |
| 2. and what a member needs, while it is live | 140 | 71 | 4 |
| 3. and what a member needs, closed or not | 220 | 71 | 5 |
| 4. rule 2 and the parents of what a need reached | 142 | 73 | 4 |
| 5. rule 4 and everything under those parents | 259 | 109 | 4 |

Rule 1 is `--under`: 8 of 71. Rule 3 adds 80 closed tasks and no live one. Rule 5 adds 119
tasks, 38 of them live, and no member of rule 2 needs one of those: they are the siblings of
something the program needed, which is another program's work.

**Rule 2 is the proposed rule.** It holds the work that is left and everything that work waits on.

From the seven labels the same rule gives 401 tasks, 137 live, in 5 stores, and adding the root
changes nothing. The two seeds disagree: the labels' scope holds 66 live tasks the root's edges
do not reach, and the root reaches 2 tasks that carry none of the labels. So a read takes roots
and labels both, and says which it was given.

**What rule 2 does not find.** One umbrella the 12-15 session counted in the program is joined
to it by `relates` and by needs on tasks that have closed. Neither it nor its four open children
carry any of the labels. Only rule 5 run over closed needs takes them in: 286 tasks from the
root, twice rule 2's, or 412 from the labels. Whether those four are the program's is a judgment
the store does not hold. The fix is in the store, once: a label on the umbrella, or a `needs`
from the program's root. A seed list kept in a query is that fix made again by every session,
differently.

## 3. What the read prints

`read.py` from the root, as the scripts mask it, abridged. A verb prints the real id on each
task's line and its title cut to 56 bytes; the byte counts include both.

```
program (1 root(s), 0 label(s) on 0 tasks): 140 tasks in 4 stores, 71 live
by store (open doing blocked · done dropped):
  A  48 0 0 · 56 1
  B  13 0 0 · 9 0
  C  8 0 0 · 3 0
  D  2 0 0 · 0 0
umbrellas (10):
  A#1  0/6
  A#3  43/46
  A#4  0/9 · waits on B 1
  A#5  0/12 · waits on B 6
  C#7  3/10 · waits on A 5, D 1
  A#10  9/9 · closed 2026-12-22
  … four more
ready blockers (10 of 20 ready; waiting · place in its store's queue · claim):
  A#11  29 · 8/15 · unclaimed
  B#12  21 · 119/138 · unclaimed
  B#13  21 · 118/138 · unclaimed
  D#16  6 · 206/223 · unclaimed
  … six more
asks (10 live): answered 3 · being answered 7
```

The four tables are the nine the ask's second comment lists, folded: size per store by status;
umbrellas with children done of all, the close date, and the stores their open needs sit in;
ready blockers ranked by the live members that wait on them, with the claim and the blocker's
place among its own store's ready tasks; the asks by answer state. The third table is the one
the question turned on: two tasks that 21 members wait on sit 118th and 119th of the 138 ready
tasks in their own store.

A member with children is an umbrella, the skill's word. Hierarchy is generic structure here
(REQUIREMENTS §3), so the read gives it no other name.

Left out: which blockers `sequence.md` does not place. The union pipeline holds the overlay, so
a verb can mark them; SQL cannot see it.

## 4. Options weighed

| | A. A recipe in the skill | B. A verb | C. A scope on `portfolio stats` | D. A view |
|---|---|---|---|---|
| A session sends | 4 calls, 2,848 B of SQL | 1 call, about 60 B | 1 call | 1 call and its own SQL |
| It gets back | 2,060 B | 2,278 B (3,017 B from labels) | the pulse tables, scoped | rows |
| Union loads | 4 | 1 | 1 | 1 |
| Surface | none | a seventh `portfolio` verb | two flags | FORMAT.md's contract |

**A. A recipe.** One recursive clause of 449 bytes leads each of four queries. It runs, and
gives the same 140 tasks, each query loading the union again. Holes: the session copies the
clause exactly or gets another scope; with `UNION ALL` in place of `UNION` the walk repeats a
task once per path to it (1,470 rows for 140 tasks capped at depth 6, 27,033 at depth 10) and
has to be capped at a depth nobody knows; it ranks by the union's `unlock`, which counts tasks
outside the scope; it has no place-in-queue column (the engine refuses the scalar subquery, so
that is a fifth query with a CROSS JOIN), no foreign needs per umbrella and no `sequence.md`;
label seeds are another arm; and the clause and the four queries are 1,501 bytes of SQL in a
reference, before a word of prose.

**B. A verb**, in the `ready`/`search` pattern: no language, a pure read like `portfolio q`.
The reach is computed in Rust over the union, as `unlock` is. Holes: it is new surface, so it
needs a ruling under REQUIREMENTS §3; the rule is fixed, so the first line must say what the
scope was; its tables are a choice a later question may outgrow, and then the answer is `q`.

**C. Flags on `portfolio stats`.** `--under` and `--label` would narrow the pulse to a scope.
That gives the first table and none of the others, so the blockers and umbrellas would be new
tables in `stats` too: a verb's worth of surface under another verb's name.

**D. A view.** A view takes no argument. A `reach` relation for every possible root is one row
per task per ancestor path; and it changes FORMAT.md, which third-party readers implement.

## 5. Recommendation

**B.** The question is asked often enough to have been asked twice in two days, the answer is
3 KB, and the rule for the scope belongs in one place. A costs 47 times the bytes sent on every
ask and leaves the rule in each session's hands.

If the surface stays shut, **A**, with the clause held by a test that replays it on the linked
fixture, and `UNION` named in it as the word that matters.

## 6. Rulings this needs

1. Is a read of a program in scope, as `search` and `stats` were ruled in, or is it SQL's job?
2. If a verb: its name. `portfolio program` is the placeholder here.
3. Seeds: root tasks, labels, or both. Proposed: both, any number of each.
4. The rule for reaching: rule 2, with no flag to widen it.
5. Whether it marks what `sequence.md` does not place.

## 7. If it is taken up

Filed from the ruling, not before: the reach and the four tables in a model module, held equal
to the recipe's SQL on the linked fixture; the verb, its `--json`, its row in DESIGN §6 and §9;
its line in the skill's `references/asks.md` and its grant; a perf row beside
`portfolio_20_repos`; TRACE. Parts 1, 2 and 4 of the ask are separate and do not wait on this.
