---
id: mw-xpjt6dp
title: "Scope the queue to a stated focus — ready --cat, --label, --under and --for, and the same on prime's next block"
category: capability/rank
seq: 540
relates: [mw-ex5x0y2]
verify: run cargo test ready_scoped_to_focus
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#63-give-the-owners-words-a-place-in-the-store-flag
  - docs/CASE-STUDY-sessions-on-0.5.md#34-not-that-one--the-queue-against-the-stated-focus
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
262 of 481 opening prompts (54%) carry a focus clause — "this session, just work documentation
update tickets, no code work". `ready` takes no filter and `prime`'s `next →` ranks by `seq` and
the last handoff, so the clause has no tracker meaning: the agent takes `next →` anyway, or
rebuilds the queue by SQL text match, about 100K tokens and no work in one session. 19 incidents,
11 at heat 3.

The owner asked for this task on 2026-11-13 — "from section 6.3, add tasks for #14 and #15". The
flag names are the case study's proposal, and they are new surface on a frozen CLI.

Done:

- `ready --cat <prefix>` (whole-segment, through `category_matches`), `--label <l>`,
  `--under <id>` (a parent's subtree) and `--for <repo>`; the flags combine as AND.
- `prime` takes the same flags and scopes its next block and also-ready. The weather stays
  whole-store, and the scoped block says what it was scoped to and how many ready tasks fall
  outside it.
- The session-start injection stays unscoped; the skill tells the agent to re-run `prime` with the
  scope its opening prompt states.
- DESIGN §6, REQUIREMENTS, the `e2e::cli_surface_frozen` golden and the SKILL.md `ready` and
  `prime` lines land in the same commit.

The case study names `--for <repo>` and not its exact reach — the answers to that repo's asks, at
the least. DESIGN §6 states it before the test is written.

## log
- 2026-11-13T20:19Z created
- 2026-11-14T00:09Z open→doing — claimed by claude (397bc047-f9e0-4d83-8722-3f996c553dee)
- 2026-11-14T01:09Z doing→done — verify exit 0 @ dfdbcc1+2

## comments
- 2026-11-14T00:53Z [claude (397bc047-f9e0-4d83-8722-3f996c553dee)] The owner ruled the reach of `--for <repo>` in the transcript of 2026-11-13. Asked which ready tasks it should keep, with three options put to him — answers plus what that repo waits on; answers only; any edge to that repo — he chose: "Answers + what it waits on (Recommended)". As put to him: ready tasks whose `answers:` names one of that repo's asks, plus ready tasks that a live task in that repo `needs:`; it reads the registry, as prime's inbox does, and with no registry it falls back to answers alone. The same question told him the four flags would be recorded in DESIGN §6 and REQUIREMENTS §M as his ruling of that date.
- 2026-11-14T01:09Z [claude (397bc047-f9e0-4d83-8722-3f996c553dee)] What landed, what was chosen, what was measured.
  
  Landed. `ready` and `prime` take `--cat <prefix>`, `--label <l>`, `--under <id>` and `--for <repo>`, ANDed. A scoped listing leads with `scope: <flags> — N of M ready (K outside)`; with nothing inside, `ready` adds `nothing ready in this scope`. `--json` carries `scope` (`cat`, `label`, `under`, `for`, `ready_outside`), null when unscoped. The code is `src/cli/scope.rs`; DESIGN §5 has the scoped queue, §6 the two rows, §7b prime's half; REQUIREMENTS has MW-M5 and TRACE its row; the skill names the flags in the `ready` bullet and says, in the session-start bullet, to re-run `prime` scoped when the prompt states a focus.
  
  Ruled by the owner in this session's transcript: the reach of `--for` — "Answers + what it waits on (Recommended)". The comment above this one has the question as put.
  
  Chosen, where the body left room:
  
  - A scope is a filter in Rust over the rows the frozen ready SQL returns. The SQL, the set's rule and the order are untouched.
  - `--under <id>` includes the task itself. Each flag is given once; there is no OR within a flag.
  - The scope line is the first line of a scoped `ready`. On `prime` it sits directly above the local `next →`, and stands alone when nothing inside is ready.
  - On `prime`, everything above the next block stays whole-store: headline, weather, inbox, asks out, the started-elsewhere block. An inbound ask past the triage age still leads under any scope — it is no task of this store, and MW-L4 is untouched. `ready`'s `asks out` and `addressed to this repo` sections stay whole too.
  - A scope that names nothing is refused: `--under` with an id the store does not hold, `--for` with a repo the registry does not hold. A repo the registry holds and this machine has not checked out is a scope, and shows what answers its asks.
  - `--for` resolves the repo through the registry by name or alias. With no registry the name is taken as typed and only the `answers:` half can be seen.
  - `portfolio ready` and `portfolio next` are not scoped; the body asks for `ready` and `prime`.
  - `e2e::cli_surface_frozen` is not re-blessed: it holds verbs and sub-verbs, and none changed. The golden that did change is `fixtures/golden/ready-alpha.json`, by one key, `"scope":null`.
  
  - The scope took `src/cli/query.rs` from 489 lines to 515, past the 500-line target. The `ready` verb and its printers moved to `src/cli/ready.rs` unchanged; `query.rs` is 325 lines and keeps the normative SQL.
  
  The skill's bytes. The body was at 8,190 of 8,192 before the two clauses and is at 8,190 after them. The room: the verify grammar block's column padding (63 bytes of spaces), `[--json]` where the same sentence already says `--json`, "the" before "tables", and the `ok. N passed`, N ≥ 1 clause, which `references/verifies.md` states under Traps. Each of the five children left needs room found the same way, or prose moved to `references/`.
  
  Measured, on the green gate behind dfdbcc1: 416 tests; §7 has `ready_1k_cold` at 28 ms and `prime_1k` at 39 ms against 100; §8 has this store's `prime` at 5,195 bytes of 6,144; §9 replays the README clean, 18 fences and 45 commands. The three-flag tests were written before the code. `ready_scoped_to_focus_for_a_repo` and `ready_scoped_to_focus_leaves_the_stale_ask_leading` passed on their first run, so they were watched red against breaks: finished tasks counted as waiting, the other repo's needs ignored, and a scope that keeps every row — the last fails all four.
  
  For the owner:
  
  1. The skill body has 2 bytes left and five children each owe it a line. Which prose moves to `references/` is his to say; nothing was moved here.
  2. An ask that leads `next →` leads under a scope too. If a stated focus should push it below the scope's own next, that is a change to MW-L4.
  3. The README's transcripts replay clean and show no scoped call; `ready --help` and `prime --help` list the four flags.
