---
id: mw-x7rh1gx
title: Stop union.py deleting a real transcript that sits where it wants a link
parent: mw-vzd5c00
category: analysis
seq: 70
verify: contains scripts/survey/union.py islink
docs:
  - scripts/survey/README.md
status: open
created: 2026-12-25T15:20Z
---
`scripts/survey/union.py <out-dir> <root>…` removes whatever sits where it
wants a link (lines 43-44: `if os.path.lexists(link): os.remove(link)`), a
regular file included. Given a live projects tree as `<out-dir>` — the
argument-order slip, since the roots are what one names first — each live
transcript a root also holds is deleted and replaced by a symlink to the root's
copy, which for a running session is the shorter one. Its only guard is that
the out directory is outside the repository.

In scratch: `live/slugA/s1.jsonl`, a regular file of 2 lines, became a link to
the archive's 1-line copy, exit 0.

**Done when** it replaces a link it made and nothing else: a path that exists
and is no symlink stops the run before anything is removed, and the message
names the path. The script's README says so.

## log
- 2026-12-25T15:20Z created
