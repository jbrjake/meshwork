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
status: open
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
