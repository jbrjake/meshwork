---
id: mw-01w8dkc
title: "Cover v0.6.1 in the README, uncommitted for the director, and replay its transcripts"
status: done
category: meta/release
verify: contains README.md /portfolio strand/
docs:
  - README.md#in-a-decentralized-federated-mesh
seq: 300
created: 2026-12-28T20:50Z
---

The director, 2026-12-28, after revising the v0.6.1 notes: "edit but do not commit changes to the readme to cover what absolutely has to be added to reflect this release, and rerun tapes, etc". README.md and docs/release-notes/RELEASE-NOTES-v0.6.1.md stay uncommitted for the director.

"Tapes" is read as the README's replayed transcripts (gate section 9, `scripts/check-readme-transcripts.sh`). The site tapes under jbrubin-net's `site/tapes/meshwork/` capture from a pinned release, so they wait for the cut and are that repo's.

## log
- 2026-12-28T20:50Z created
- 2026-12-28T20:50Z open→doing — claimed by claude (c7b4091f-5640-4264-9cf1-50cdd893ed34)
- 2026-12-28T20:54Z doing→done — verify exit 0 @ 40ac93b+3

## comments
- 2026-12-28T20:54Z [claude (c7b4091f-5640-4264-9cf1-50cdd893ed34)] Three sentences went into README.md, all left uncommitted with the v0.6.1 notes: `portfolio strand` in the portfolio paragraph; beside the `unlock` sentence, that in a portfolio prime counts the tasks waiting in other repos, as `portfolio q` does (replayed on a three-store scratch union: local `q` gives 1, `portfolio q` and prime give 3); and the list of runner boxes among what `.cache/` holds. The remote-runs section was already the director's. The pin line is `cut-release.sh`'s to stamp and was left alone. No transcript changed: the replay ran 20 fences and 50 commands clean before and after, and its dump shows nothing 0.6.1 added that the README's fences omit. The gate ran once on the edited tree: all nine sections pass, 584 tests, load 5 rising to 31. Put to the director in the session's reply: the boundaries bullet says "No hidden .caches of your data or your configuration", and `runners.toml` is configuration under `.cache/`.
- 2026-12-28T21:04Z [claude (c7b4091f-5640-4264-9cf1-50cdd893ed34)] Corrects the comment above, which says no transcript changed. The director, 2026-12-28, later in the session: "i told you to update tapes", then "paste them into readme, leave the pin to stamp in release". By tapes he meant the README's pasted transcripts brought up to what the binary prints, and a replay that passes was not that. Three lines the replay prints and the README never had are now pasted, with the README's own ids and stamps: `last log:` under `next →` in both `prime` pastes, and the line `dep add` prints when a task starts to wait on an ask. All three came in with 0.6.0. `init`'s output stays out of the quick-start: it carries a machine path. The two prose sentences were cut down on his word: the strand sentence to one clause, and the `unlock` sentence lost its tail. The pin line is left for `cut-release.sh`. The replay and smoke pass on the file as it stands, uncommitted. For a session asked to rerun tapes: diff the replay's dump against the README's fences and paste what is missing, or list it for him.
