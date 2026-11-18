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
status: doing
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
handoff: |
  Nothing is written for this one yet: no test, no code.
  
  Ask first. The body leaves one thing to the owner and says DESIGN §6
  states it with the flag: how his answer is recorded in his words, and
  how it releases the task. Put it to him before the test is written. What
  exists today: `reopen` is what takes a task out of `blocked`, and
  `references/verifies.md` has the owner-gated hold — a dated line he
  writes that a `contains` verify waits for.
  
  Where it goes. `block` is `src/cli/transition.rs`; `blocked-reason` is
  written with `set_scalar` in two places there — `rewritten`, for the
  transition, and `block` itself, for a `block` on a task already blocked.
  A new field parses in `src/parse.rs` beside `blocked_reason`, and
  FORMAT.md names it in the same commit. `prime`'s sections are laid out
  in `src/cli/prime_render.rs` `assemble`; a block that leads above the
  inbox is a file of its own, as `src/cli/prime_doing.rs` is
  (prime_render.rs is 590 lines of 750). `next →` and `ready` read
  `query::READY_SQL`, which takes `status = 'open'` only, so a task
  blocked with `--owner` is out of both already — pin that in the test,
  add no filter. The lint code goes beside `ruling-without-quote` in
  `src/lint_prose.rs`.
  
  What it costs. `prime` has 6,144 bytes; this store measured 5,195 at the
  last gate. A capped block gives rows back through `cli/pulse.rs` `fit`,
  which takes the starting `Cuts`: a field and a step, as
  `doing_elsewhere` has, and
  `cli::pulse::tests::fit_gives_up_the_least_first` holds the order.
  
  Rules this session paid for:
  - Run `cargo clippy --all-targets -- -D warnings` before the gate. It
  failed a gate here on `too_many_lines` (100, `prime::run`) and on a
  struct named like its own field.
  - The gate's exit is the `gate exit=` line in its log. The background
  task reported 0 on a red gate.
  - A file the change takes past 500 lines is a new §5 warning and part
  of the task: `ready` moved out of `query.rs` to `ready.rs` for that.
  - SKILL.md's body is at 8,190 of 8,192 and this task owes it the `block
  --owner` clause. The padding and the duplicated clauses are spent; the
  owner has been told the next room is prose moved to `references/` and
  that which prose is his to say.
  - `fixtures/golden/ready-alpha.json` holds `ready --json` byte for byte.
  A new key is `MESHWORK_BLESS=1 cargo test ready_golden` and a reviewed
  diff.
  - The README replays `prime` and `ready` unscoped: a new line of output
  is tolerated and reported to the owner, a changed line is not.
claimed-by: claude (844bd93a-75f0-4945-841e-31a50a677ea3)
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

## comments
- 2026-11-18T14:12Z [claude (844bd93a-75f0-4945-841e-31a50a677ea3)] Owner ruling, in session on 2026-11-18. Asked "how is your answer recorded in your words, and what releases the task back into ready?", with three options put to him (a `reopen --answer` flag; `comment` then plain `reopen`; a dated line he hand-writes), he chose "reopen --answer (Recommended)". As described to him: `reopen <id> --answer "<your words>"` is one more flag; the agent types his reply verbatim from the transcript; it lands as a quoted comment on the task, the question field is cleared, and the task is open again; a plain `reopen` on an owner-held task is refused and names the flag.
