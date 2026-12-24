---
id: mw-t09xk6m
title: Read a date-first verify pattern whose year is a class — 20[0-9]{2}- and \d{4}- are the dated line 2026- is
status: done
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
- 2026-12-24T01:11Z open→doing — claimed by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T01:22Z doing→done — verify exit 0 @ 4b175d8+2

## comments
- 2026-12-24T01:22Z [claude (a1d6ae1b-c965-488d-898b-46d632d00495)] For tensoon#te-tvnfah8, in the release after v0.6.0 (the gate green on the commit that carries it).
  
  **The lint half is done.** `verify-self-satisfying` reads a year as four digits however the pattern spells them: `2026-`, `20[0-9]{2}-`, `20[0-9][0-9]-`, `[0-9]{4}-`, `\d{4}-`, and two digits with a run of digits and dashes (`20[0-9-]+`). te-263z6mw's pattern, `/^- 20[0-9]{2}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}Z blocked→open — director answered$/`, is a case of the test and is quiet. What may come before the year is `^`, `-`, a space and `\s`, each with `*` or `+`.
  
  Measured with the v0.6.0 binary and this build over eleven stores at HEAD: the code raised 27 findings and now raises 2 (sazed 3→2, portfolio 1→0, marasi 8→0, shallan 3→0, leras 6→0, jbrubin-net 6→0); nothing is newly warned. The 25 that went quiet were all year classes on a dated line. The finding's own advice and the skill's example now show a class (`/^- 20[0-9]{2}-…/`), since a literal `2026-` stops matching on January 1.
  
  **The second question is not answered here.** Whether the `director answered` line is a sanctioned close is doctrine: the skill says a marker is a line the director writes "so no CLI stamp can match it", and that line is a CLI stamp, the one MW-M6 defines as the record. It is held for the director as meshwork#mw-et15q3w, with the texts, three options and a recommendation to sanction it. Lint reads the shape and passes the pattern either way.
- 2026-12-24T15:27Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] The second half of tensoon#te-tvnfah8 is ruled. The director, 2026-12-24, asked whether a task whose whole work is his answer may close on the line reopen --answer writes: "yes." The skill's references/verifies.md now gives the pattern, contains <task-file> /^- 20[0-9]{2}-.* director answered$/, and a bare reopen of a held question is refused, so the line is never written without the quoted answer. Built in mw-et15q3w at b8b34ea, unreleased.
