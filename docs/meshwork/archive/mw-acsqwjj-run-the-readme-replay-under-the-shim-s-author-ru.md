---
id: mw-acsqwjj
title: Run the README replay under the shim's author rule so its authored lines carry a session id
status: done
category: meta/readme
verify: "all(lacks scripts/check_readme_transcripts.py /MESHWORK_AUTHOR\"\\] = \"claude\"/, contains README.md /handoff by claude \\(/)"
docs:
  - CLAUDE.md#gates
seq: 5
created: 2026-12-07T15:44Z
---

scripts/check_readme_transcripts.py sets MESHWORK_AUTHOR=claude and runs the binary directly, so every authored line the README pastes reads 'claude' where a session through the shim (hooks/meshwork) writes 'claude (<session id>)'. The replay takes its author from the shim's own lines and a fixed session id, and the README's authored lines and its pasted task file are regenerated from what the replay prints. The README is the director's: its lines are left uncommitted for him.

## log
- 2026-12-07T15:44Z created
- 2026-12-07T15:51Z open→done — verify exit 0 @ 25a2abd+22

## comments
- 2026-12-07T15:51Z [claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)] The replay runs hooks/meshwork's own lines over the binary under test, in one session whose id is derived in the script; it holds the task file the README pastes to the store's file, whole; it fails a README command that passes --as or MESHWORK_AUTHOR. Seven README lines were copied from its output and four commands lost '--as claude'; the director approved them in the transcript on 2026-12-07. scripts/demo.sh still runs its authored commands with '--as demo': a person-run script with no session, put to the director and not changed.
