---
id: mw-1gmfqsc
title: "Give prime's headline words for a store with no tasks — the count is empty, and the line reads governor —  · 1 ask unanswered"
status: done
category: cli/prime
verify: run cargo test prime_headline_says_a_store_has_no_tasks
docs:
  - docs/DESIGN-meshwork.md#7b-prime-as-materialized-handoff-owner-ruled-2026-08-06-four-rounds-lands-with-mw-a8tv
seq: 80
created: 2026-12-03T03:53Z
---

`prime`'s first line has nothing between the dash and the asks tail when the store holds no
task:

    governor —  · 1 ask unanswered, oldest 0d

With no ask either it ends on the dash. `counts_line` (`src/cli/prime_render.rs`) joins the
statuses that have a count, and a store with no task has none. Observed 2026-12-02 at 7acd2b6
and on the v0.5.3 release binary, in a scratch store another repo had addressed an ask to.

The line says the store has no tasks. A store with a task prints the bytes it prints today, and
`--json` keeps `counts: {}`.

The owner, 2026-12-02, in session: "if prime looks bad with an empty count that needs to be
fixed."

## log
- 2026-12-03T03:53Z created
- 2026-12-03T04:01Z open→doing — claimed by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:04Z doing→done — verify exit 0 @ 0a4161d+12

## comments
- 2026-12-03T04:04Z [claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)] `prime_render::counts_line` says `no tasks` when no status has a count and no file is invalid. `e2e::prime_headline_says_a_store_has_no_tasks` was red on `work — ` before the change; it holds the fresh store, the same store after one `add` (`work — 1 open`, the bytes it always printed), `--json`'s empty `counts`, and a registered store with no task and one ask addressed to it (`beta — no tasks · 1 ask unanswered, oldest 21d`). The other listings were checked on a scratch store with no task and one ask in, and already use words: `ready` prints `nothing ready`, `blocked` `nothing blocked`, `asks` `(none)`, `stats` `(nothing counted)`. The v0.5.3 release binary prints the empty count on the same store, so this predates the work since that release.
