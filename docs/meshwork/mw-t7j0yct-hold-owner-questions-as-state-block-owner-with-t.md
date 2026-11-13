---
id: mw-t7j0yct
title: "Hold owner questions as state — block --owner with the question, led in prime as questions to put to the owner, skipped by next →, and a lint code for sign-offs parked in prose"
category: core/lifecycle
seq: 550
relates: [mw-cakmb0f]
verify: "all(run cargo test block_owner_question_leads_prime, run cargo test lint_owner_gate_in_prose)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#63-give-the-owners-words-a-place-in-the-store-flag
  - docs/CASE-STUDY-sessions-on-0.5.md#33-ask-me--owner-questions-have-no-channel
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---

Eighteen incidents, fourteen at heat 2 or 3, share one mechanism: the agent reaches a decision it
believes is the owner's and writes it down instead of saying it — in a handoff, a closing comment,
a `block --reason`, or a verify that waits for a sign-off line. The owner does not read those; the
next agent reads them as a standing gate. "why are you 'holding something on owner ruling' and not
PAUSING TO ASK ME QUESTIONS" — typed while present in the session. `block <id> --reason` takes
such a hold like any other prose.

The owner asked for this task on 2026-11-13 — "from section 6.3, add tasks for #14 and #15" — and
ruled its surface the same day: asked whether to build the flag or a reserved label, he chose the
flag, "block --owner". It is new surface on a frozen CLI, so DESIGN §6 changes with it.

Done:

- `block <id> --owner "<question>"` records the question as state, apart from a prose reason.
- `prime` leads with such tasks, above the inbox and `next →`, worded as an instruction to the
  agent: put these to the owner before any other work. `next →` and `ready` skip them.
- How the owner's answer is recorded, in his words, and how it releases the task is written into
  DESIGN §6 with the flag.
- A lint code warns on a live task whose handoff, block reason or verify names an owner sign-off
  with no such record — beside `ruling-without-quote` in `src/lint_prose.rs`.
- DESIGN §6, FORMAT.md (the field), the `e2e::cli_surface_frozen` golden and the SKILL.md `block`
  line land in the same commit.

## log
- 2026-11-13T20:19Z created
