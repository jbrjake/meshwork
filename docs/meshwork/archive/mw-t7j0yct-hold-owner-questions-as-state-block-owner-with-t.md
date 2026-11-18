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
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
needs: [mw-hdz77pd]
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
- 2026-11-14T01:10Z handoff by claude (397bc047-f9e0-4d83-8722-3f996c553dee)
- 2026-11-18T14:12Z open→doing — claimed by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
- 2026-11-18T14:44Z doing→done — verify exit 0 @ 6caee1a+34

## comments
- 2026-11-18T14:12Z [claude (844bd93a-75f0-4945-841e-31a50a677ea3)] Owner ruling, in session on 2026-11-18. Asked "how is your answer recorded in your words, and what releases the task back into ready?", with three options put to him (a `reopen --answer` flag; `comment` then plain `reopen`; a dated line he hand-writes), he chose "reopen --answer (Recommended)". As described to him: `reopen <id> --answer "<your words>"` is one more flag; the agent types his reply verbatim from the transcript; it lands as a quoted comment on the task, the question field is cleared, and the task is open again; a plain `reopen` on an owner-held task is refused and names the flag.
- 2026-11-18T14:44Z [claude (844bd93a-75f0-4945-841e-31a50a677ea3)] Built as ruled. What the body left open and how it was settled, for whoever reads this later:
  
  - `--owner` alone still writes a `blocked-reason` ("a question for the owner"). FORMAT.md requires a non-empty reason on a blocked task, and keeping that true meant `blocked`, `why`, the weather and any third-party reader needed no change.
  - `owner_question` is a `tasks` column, appended last. The body asked only for the field in FORMAT.md; the column is there because a question held as state that `q` cannot reach gets rebuilt from prose.
  - The prime block has no budget cut. It is capped at five rows and everything below it gives way first.
  - `reopen --answer` needs an author for the comment and refuses with none; it refuses an empty answer and the `<placeholder>`.
  - `owner-gate-in-prose` is a phrase list over the block reason and handoff, and a pattern (`owner <verb>ed`, `owner:`) over the verify. It was calibrated on the sibling stores' live tasks on 2026-11-18: at least eighteen verifies there wait on a line the owner writes, and will draw it. It cannot tell a hold the owner placed from one nobody asked about.
  - New surface took a requirement, MW-M6, as the scoped queue took MW-M5.
  
  Not done, and the owner told so: the README shows none of this.
