---
id: mw-1hamrhy
title: "Make the README's install snippet extract to a temporary directory and move the binary in, as the skill's install reference does"
status: done
category: meta/release
discovered-from: mw-ek8zmzg
verify: contains README.md mktemp
docs:
  - README.md#getting-it
seq: 108
created: 2026-12-07T18:36Z
---

The director, 2026-12-07, on the README and v0.6.0 notes draft: "i'm good with the readme and release notes, they can be committed. update the install snippet first." The snippet under 'getting it' pipes curl into tar inside ~/.meshwork/versions/, so a download that is cut off leaves a partial binary in the cache. README.md and the notes are then committed together.

## log
- 2026-12-07T18:36Z created
- 2026-12-07T18:36Z open→doing — claimed by claude (565f42df-a68d-40cf-902c-363149079e32)
- 2026-12-07T18:38Z doing→done — verify exit 0 @ 88df376+21

## comments
- 2026-12-07T18:38Z [claude (565f42df-a68d-40cf-902c-363149079e32)] The snippet was run as README.md has it, lifted from the file, under bash and zsh, against the stub `curl` in `tests/bin/` with a scratch HOME. A good tarball: the binary lands in the cache and runs. A 404, and a tarball cut off halfway: no binary in the cache, exit 127 at the closing `--help`, no temporary directory left behind. The snippet at HEAD, on the same cut-off tarball: a 4,000,043-byte partial file in the cache.
  
  It differs from the skill's install reference in one way: it does not run the binary before the move. tar's exit decides the move, and the closing `--help` shows the reader the result.
  
  README.md and the v0.6.0 notes are committed together, as the director said in session: "i'm good with the readme and release notes, they can be committed."
