---
id: mw-x7rh1gx
title: Stop union.py deleting a real transcript that sits where it wants a link
parent: mw-vzd5c00
category: analysis
seq: 70
verify: contains scripts/survey/union.py islink
docs:
  - scripts/survey/README.md
status: done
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
- 2026-12-25T17:23Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:28Z doing→done — verify exit 0 @ bcc95fe+3

## comments
- 2026-12-25T17:28Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built as filed. `union.py` lists every path the tree would get, then stops at the first that is there and is no link, before anything is made or removed; the message names the path and says the out directory comes first. A link is replaced as before. The docstring and the README's run block say so.
  
  Re-run in scratch, the body's case with a session directory beside the transcript:
  
  - HEAD's script, live tree where the out directory goes: the 2-line live transcript became a link to the archive's 1-line copy, a second session's link was added to the live tree, and the run then died on the session's own directory (`PermissionError` from `os.remove`), exit 1. So it both deleted and crashed.
  - this script, same arguments: exit 1, the path named, the transcript still a file of 2 lines, nothing added.
  - this script, the right order, run twice: links made, then replaced, exit 0 both times.
  
  The scripts have no test tier, so the verify is the text check it was filed with. The probe is not kept in the tree.
