---
id: mw-zce4pny
title: "Draft the README's words for what it never covers — director questions, queue scope, docs links, block and drop, labels and umbrellas, children done, the skill's grant, spec drift, mentions, the store config — uncommitted, for the director's pass"
status: done
category: meta/readme
verify: "all(contains README.md /--director/, contains README.md /children done/, contains README.md /--under/, contains README.md /--docs/, contains README.md /config\\.toml/, contains README.md /spec-drift/)"
docs:
  - README.md#the-command-line-workflow
  - docs/release-notes/RELEASE-NOTES-v0.6.0.md#questions-for-the-meatbag
created: 2026-12-05T17:01Z
---

The director asked (2026-12-05, in session) for a draft, not a commit: weave
into README.md what a review of the v0.6.0 notes, the skill and the project
site found it never covers, in the README's own voice. The draft stays
uncommitted in the tree for his pass; he commits.

What the review found missing:

- questions for the director: `block --director`, `reopen --answer`, prime
  leading with them
- scoping the queue: `--cat`, `--label`, `--under`, `--for` on `ready` and
  `prime`
- `docs:` links: `--docs`, `show <id> --docs`
- the lifecycle past start and close: `block`, `drop`, `reopen`, `show`,
  `search`, `tree`, `verify <id>`, the five statuses
- structure past `needs`: labels, `--parent`, `--from`, `--relates`, and
  `children done` in the verify list
- what the skill does, and that the plugin grants every verb
- spec drift without running the audit: `lint`'s `spec-drift`, prime's
  weather, `spec list`, `portfolio spec audit`
- ids named in prose: `mentions`, what `start` lists
- the store config, `docs/meshwork/config.toml`, and the per-clone
  `docs/meshwork/.cache/`

Every transcript the draft adds is pasted from a real run and replays under
`scripts/check-readme-transcripts.sh`; no line an existing transcript pastes
changes.

## log
- 2026-12-05T17:01Z created
- 2026-12-05T17:01Z open→doing — claimed by claude (2148c501-b6c6-4895-a557-8ee51246e260)
- 2026-12-05T17:07Z handoff by claude (2148c501-b6c6-4895-a557-8ee51246e260)
- 2026-12-05T18:16Z doing→done — verify exit 0 @ 2a3299e+19

## comments
- 2026-12-05T17:07Z [claude (2148c501-b6c6-4895-a557-8ee51246e260)] The draft is in README.md in the working tree, uncommitted, at 41,885 bytes against HEAD's 35,596. Fourteen insertions, two of them transcripts: `ready --cat engine` under exploring tasks, and block --director / prime / reopen --answer under a new `### questions for you` after session priming. The rest is prose in existing sections: the other edges, labels and --docs under adding tasks; show, tree and search under exploring; verify <id> and `children done` under closing; the plugin's grant and the five-minute clock under shell execution; block, drop, reopen and the five statuses under work loop; ids named in prose under session priming; attach, lint's scopes, ready-stale and config.toml under it's file-based; spec-drift, spec list and portfolio spec audit under the spec section; the 14-day inbound request and show <repo>#<id> under the federated section; .cache under boundaries; what the skill teaches under claude skill.
  
  Observed this session: `scripts/check-readme-transcripts.sh` on the tree's README.md printed `OK — 20 fences, 50 commands replayed clean` (HEAD's is 18 and 46). A copy with one pasted line made wrong failed at that line, exit 1. Every pre-existing command's full output is byte-identical between HEAD's README and the draft once stamps and hashes are normalized, so no line an existing transcript pastes changed. `scripts/smoke.sh` exit 0. The full gate was not run.
  
  Lines the binary prints that existing transcripts omit, found in the full dump and left alone: `last log: <stamp> handoff by claude` under prime's `next →`, and dep add's second line, `… now waits on an ask to governor, filed today — it is held out of ready until … is done; if the work can run now, relates is the edge: …`.
  
  One sentence rests on the skill's frontmatter and on no interactive session: that the plugin's grant covers `close --approve`.
- 2026-12-05T18:16Z [claude (2148c501-b6c6-4895-a557-8ee51246e260)] Landed at 2a3299e. The director revised the draft in two passes and said "commit it and proceed" in session; the commit is README.md alone, 62 insertions and 7 deletions against the README before it. He kept all fourteen insertions, reworded most, and cut three sentences: the enter-key line under shell execution, the bare-reopen aside, and the file-it-three-times line under search.
  
  Observed at 2a3299e, this session: `./verify_meshwork.sh` printed `verify_meshwork: ALL SECTIONS PASS`, exit 0, 451 tests, README replay `OK — 20 fences, 50 commands replayed clean`, prime 5371B of 6144B.
  
  Left as the director wrote it after it was flagged: line 372 says a task waiting on its needs "doesn't show in prime's backlog", and prime's weather counts such a task in its `backlog` number.
  
  Still unverified in an interactive session: that the skill's grant covers `close --approve`, which the README now states under shell execution.
