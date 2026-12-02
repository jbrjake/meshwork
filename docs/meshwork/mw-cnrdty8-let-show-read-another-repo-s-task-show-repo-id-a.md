---
id: mw-cnrdty8
title: "Let show read another repo's task — show <repo>#<id> and a sibling's prefixed id render through the registry, read-only"
category: core/portfolio
seq: 150
verify: run cargo test e2e::show_sibling_task_through_registry
docs: [docs/CASE-STUDY-sessions-on-0.5.md#63-give-the-owners-words-a-place-in-the-store-flag, docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show]
status: open
created: 2026-12-02T15:39Z
parent: mw-pgdgnfm
---
Ruled in. The owner, 2026-12-02, in session: "i would like to be able to show on another repo's
task." This is the third part of the case study's item 17 (`show <repo>#<id>` read-only through
the registry). The other two parts, `show a b c` and `show --brief`, were not ruled and are not
here.

Today `show` refuses a sibling's id. `not_found` in `src/cli/show.rs` (mw-48mzck9) resolves a
`repo#id`, or a bare id whose prefix is a registered sibling's alias, through
`registry::quiet_load` and `registry::load_stores`, and prints where the task lives and the
`(cd <root> && ./docs/meshwork/meshwork show <id>)` one-liner. The case study counted a sibling's
id refused 33 times in 585 sessions, and one session spent seven `cd` + `show`/`comment` round
trips answering seven asks.

The work: where `not_found` finds the home store today, render the task from that store instead
of refusing — the same view local `show` prints, with a first line that names the repo it was read
from. It stays a pure read: no write to the sibling's store, no claim, no log line, nothing that
moves its bookmark. Both spellings resolve: `marasi#ma-3evfk83` and `ma-3evfk83`. Without a
registry, or for a prefix no registered store owns, the output is today's "not found". `--docs`
and `--json` work the same through the registry.

A model to read first: `asks` already reads an answering task's last comment from another store
through the registry (mw-4aqk818, `src/cli/asks.rs`).

The sibling may pin an older binary than this one. Its task files are read with this binary's
parser, which is how `portfolio q` and `asks` already read them.

## log
- 2026-12-02T15:39Z created
