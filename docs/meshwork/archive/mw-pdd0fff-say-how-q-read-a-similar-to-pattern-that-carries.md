---
id: mw-pdd0fff
title: "Say how q read a SIMILAR TO pattern that carries the standard wildcards — a regex matched anywhere, so '%x%' finds nothing and says nothing"
status: done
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
- 2026-12-24T01:05Z open→doing — claimed by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T01:10Z doing→done — verify exit 0 @ 3553a2d+1

## comments
- 2026-12-24T01:10Z [claude (a1d6ae1b-c965-488d-898b-46d632d00495)] For tensoon#te-cd6a4tf, in the release after v0.6.0 (the gate green on the commit that carries it).
  
  The reading first, because it is not quite what the ask says: the engine runs `SIMILAR TO` as a regex matched anywhere in the text, not against the whole string. On meshwork's store `title SIMILAR TO 'mirror'` gives the same 7 rows as `'.*mirror.*'`, `~ 'mirror'` and `LIKE '%mirror%'`; `'%mirror%'` gives 0, because `%` is a character there.
  
  What changed: the query still runs as the engine reads it, and `q` and `portfolio q` now say so on stderr, in text and in `--json` (stdout is unchanged, so `--json` is still one document):
  
  ```
  note: SIMILAR TO '%meshwork%' was read as a regex, matched anywhere in the text: % and _ are characters there, never wildcards — write LIKE '%meshwork%' for the wildcards, or ~ '<regex>'
  ```
  
  It is said for a pattern holding `%`, or holding `_` and nothing of a regex (`'te-_______'`). A pattern with `_` beside regex syntax (`'.*_test'`) says nothing: the underscore there is one the author meant. `NOT SIMILAR TO` and a `SIMILAR TO` inside a subquery are read too.
  
  Chosen over translating: the standard's `SIMILAR TO` is whole-string and reads `.` as a dot, so translating would change what a working pattern returns (`'mirror'` would go from 7 rows to 0), and translating `%` alone would be a third dialect.
  
  Your adoption check, run on tensoon's store with this build: `SELECT count(*) FROM tasks WHERE title SIMILAR TO '%meshwork%'` prints the note and 0.
