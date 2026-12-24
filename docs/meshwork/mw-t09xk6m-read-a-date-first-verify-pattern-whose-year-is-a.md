---
id: mw-t09xk6m
title: Read a date-first verify pattern whose year is a class — 20[0-9]{2}- and \d{4}- are the dated line 2026- is
status: open
category: core/lint
answers: tensoon#te-tvnfah8
verify: run cargo test lint::verify_self_satisfying_reads_a_year_written_as_a_class
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
seq: 10
created: 2026-12-24T01:11Z
---

tensoon#te-tvnfah8, its first half: `verify-self-satisfying` reads a pattern as date-first
only when, past `^`, `-` and spaces, it opens with four digits and `-`. A year written as a
class is the same appended, dated line and is warned: `^- 20[0-9]{2}-`, `^- \d{4}-`,
`^- [0-9]{4}-`. A literal `2026-` stops matching on January 1, so the pattern that survives
the year is the one that keeps the warning.

**What.** A year is four digits however the pattern spells them: a digit, `[0-9]` or `\d`,
each alone or counted (`{2}`, `{4}`), adding up to four before the `-`. What may come before
the year is unchanged in kind and said exactly: `^`, `-`, a space, `\s`, each with `*` or `+`
after it. Today's trim drops `\` and `s` as loose characters, which would eat the `\` of `\d`.

**Not here.** Whether a pattern that waits on the line `reopen --answer` writes is a
sanctioned close is the ask's second half. It is doctrine, and it is held for the director in
the task this one names as its follow-up.

**Done when** `run cargo test lint::verify_self_satisfying` passes with the year-class cases in it.

## log
- 2026-12-24T01:11Z created
