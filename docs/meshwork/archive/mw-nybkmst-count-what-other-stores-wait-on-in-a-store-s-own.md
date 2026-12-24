---
id: mw-nybkmst
title: "Count what other stores wait on in a store's own reads, and answer what holds a program up in one read"
category: core/graph
answers: portfolio#po-yjxepa2
verify: children done
seq: 50
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: done
created: 2026-12-24T01:31Z
blocked-reason:
---
portfolio#po-yjxepa2, in its four parts, one child each. The ask and its two comments carry the
evidence: on 2026-12-14 `why po-zbj8683` said `unlocks 0` of a task 51 tasks in four stores
waited on, and on 2026-12-15 a program's status took 21 `portfolio q` calls, four refused. The
director, 2026-12-15, quoted in the ask's second comment: "It is absurd for you to not be able
to readily answer something like this with meshwork."

`portfolio q` over `graph` already has the right numbers (`unlock` 51, `depth` 22). The
store's own reads do not consult the union, though prime loads it for the inbox.

Order: the refusal (small), the two counts, then the proposal, which is the director's to rule.

## log
- 2026-12-24T01:31Z created
- 2026-12-24T14:32Z open→blocked — a question for the director: Part 3 of portfolio's ask, what holds a program up: is one read of a program in scope as a verb, or does it stay SQL? Recommended: a verb, one call of about 60 bytes for a 2 to 3 KB answer, its scope the seeds, everything under them, and every live task a member needs in any store. The other way is a recipe in the skill: four portfolio q calls, 2,848 bytes of SQL each time, and no place-in-queue or sequence.md. docs/pending/PROPOSAL-program-read.md has the measurements and, in section 6, the five rulings: in scope or not, the name, roots or labels or both as seeds, the one rule for reaching, and whether it marks what sequence.md does not place.
- 2026-12-24T15:19Z blocked→open — director answered
- 2026-12-24T20:11Z open→done — verify exit 0 @ 8567e57+5

## comments
- 2026-12-24T15:19Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] director, asked "Part 3 of portfolio's ask, what holds a program up: is one read of a program in scope as a verb, or does it stay SQL? Recommended: a verb, one call of about 60 bytes for a 2 to 3 KB answer, its scope the seeds, everything under them, and every live task a member needs in any store. The other way is a recipe in the skill: four portfolio q calls, 2,848 bytes of SQL each time, and no place-in-queue or sequence.md. docs/pending/PROPOSAL-program-read.md has the measurements and, in section 6, the five rulings: in scope or not, the name, roots or labels or both as seeds, the one rule for reaching, and whether it marks what sequence.md does not place.": "go for it, program read as verb. both as seeds. but document the sql it uses."
- 2026-12-24T16:46Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] The director, 2026-12-24, by this session's question dialog: the read is named "strand" (the verb is `portfolio strand`), and on marking the ready blockers `sequence.md` does not place, "No mark". Both answers are recorded on mw-bn7aesh. On the gate failing its perf section alone under load from other work on the machine: "dude i have other stuff working on this box and you can't hold everything up waiting for it to be free".
- 2026-12-24T18:06Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] The director, 2026-12-24, after three finished tasks sat unclosed for 100 minutes behind a perf section that fails under the load of his other work: "I TOLD YOU NOT TO WAIT FOR THAT! YOU CAN'T JUST LEAVE THE TASKS OPEN INDEFINITELY WAITING FOR A FREE BOX THAT WON'T OCCUR ANYTIME SOON!" mw-20317vg, mw-n39xaef and mw-5tgsk7r closed on that word: each verify exit 0, and two whole gates on 195bebe green in every section but perf (medians 109 to 403 ms against 100 at load 40 to 60). CLAUDE.md session ritual 3 now carries the rule.
- 2026-12-24T20:11Z [claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)] Answer to portfolio#po-yjxepa2, all four parts, at meshwork `8567e57`. None of it is in a release yet: v0.6.0 is the last tag, the portfolio pins a release, and a cut is the director's call. All of it is local and unpushed.
  
  1. **What other stores wait on, in a store's own reads** (mw-20317vg). Where a registry is present `why <id>` takes `unlocks` from the union, and its line ends `over N stores`. `q` over `graph` still counts this store's alone; `portfolio q` counts the union's.
  2. **`owed to others` and `ready --for <repo>` agree** (mw-f5mcp7g). Prime's count is the union's, the set `ready --for` reads.
  3. **One read of what holds a program up** (mw-kjpm691, mw-5tgsk7r, mw-bs2wtm9, mw-bn7aesh). The director ruled it a verb and named it: `portfolio strand <repo>#<id>… --label <l>…`. A strand is what the seeds reach: the seeds, everything under a member by `parent`, and every live task a member `needs`, in any store. It prints size by store, the umbrellas, the ready blockers ranked by the live members that wait on each with their place in their own store's queue and their claim, and the live asks. It is a pure read and never prunes `sequence.md`. Run for this ask's own question on 2026-12-24, `portfolio strand portfolio#po-g4h4x6z --label faces --label f0 --label f1 --label f2 --label f3 --label f4 --label f5`: 405 tasks in 5 stores, 136 live, in 35 lines and 2,898 bytes. It does not mark what `sequence.md` does not place, by his ruling ("No mark"). Each table's SQL is in the skill's `references/strand.md`, to run and adapt under `portfolio q`.
  4. **A recursive CTE's column list** (mw-2gxezkc, mw-n39xaef). The refusal says where the list holds and what the name is inside the recursive arm, and the skill's queries reference says a walk over edges recurses with `UNION`. The ask's premise was off by one step: the list is applied after the CTE, and only the recursive arm keeps the first arm's names.
  
  Also fixed on the way (mw-3ah4ay5): `q --json` and `portfolio q --json` return every integer and float as a JSON number. `length()` and `row_number()` came back as strings.
