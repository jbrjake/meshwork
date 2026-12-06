---
id: mw-xwtjrgn
title: Make the archive command import todo prints run in a repo with no docs/archive/
status: done
category: core/import
parent: mw-n4csnfp
discovered-from: mw-1ff5x2a
verify: run cargo test import_hint_command_runs_as_printed
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
seq: 85
created: 2026-12-06T14:13Z
---

`import todo` ends by printing a command for archiving the source:

    next: review with `meshwork ready` + `lint`, then archive the source (git mv TODO.md docs/archive/) — history never deletes

Run as printed in a repo with no `docs/archive/`, it fails:

    fatal: destination directory does not exist, source=TODO.md, destination=docs/archive/

Most adopters have no such directory. Asked on 2026-12-06 whether the
imported TODO.md is deleted or archived, the director said "archive." (the
answer is recorded on the task this one was filed from). So this is the
command an adopter is told to run, and `references/adopt.md` step 5 carries
the same one.

Done: the hint prints a command that makes the directory first, and a test
runs the printed command in a fresh repo and finds the file moved.

## log
- 2026-12-06T14:13Z created
- 2026-12-06T14:13Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:19Z doing→done — verify exit 0 @ 255438b+21
