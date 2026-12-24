---
id: mw-pdd0fff
title: "Say how q read a SIMILAR TO pattern that carries the standard wildcards — a regex matched anywhere, so '%x%' finds nothing and says nothing"
status: open
category: core/query
answers: tensoon#te-cd6a4tf
verify: run cargo test e2e::q_similar_to
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
seq: 10
created: 2026-12-24T01:05Z
---

tensoon#te-cd6a4tf: `q` runs `SIMILAR TO` as the engine does, as a regex matched anywhere in
the text, so the SQL-standard wildcards are literal characters. On this store at e1d34fb:
`title SIMILAR TO '%mirror%'` gives 0 rows, `'.*mirror.*'` and `'mirror'` give 7 each, and
`LIKE '%mirror%'` gives 7. The query succeeds, so nothing says the pattern was read another
way; tensoon's sweep for holds came back empty and read as a clean store.

**What.** When a query that ran carries a `SIMILAR TO` whose pattern is a string holding `%`,
or holding `_` and nothing a regex gives meaning to, `q` and `portfolio q` say on stderr how
the pattern was read and what to write: `LIKE` for the wildcards, `~` for a regex. The rows
print as the engine gave them, in text and in `--json`.

**Why a note and no translation.** The engine's reading is the one a session already gets
(`'mirror'` matches anywhere; the standard's `SIMILAR TO` is whole-string and reads `.` as a
dot). Translating `%` alone would be a third dialect, and translating to the standard would
change what a working pattern returns.

**Why `_` is narrower.** `_` is an ordinary character in most regexes (`'.*_test'`), and a
note on every such query is noise. A pattern with `_` and no regex syntax reads as a `LIKE`
pattern, so that one is said.

**Done when** `run cargo test e2e::q_similar_to` passes.

## log
- 2026-12-24T01:05Z created
