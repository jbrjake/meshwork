---
id: mw-zykh772
title: "Write the pre-release pass as one script and run it for v0.6.0 — scripts/preflight.sh, every finding fixed or put to the director"
status: done
category: meta/scripts
verify: "all(exists scripts/preflight.sh, contains CLAUDE.md scripts/preflight.sh)"
docs:
  - CLAUDE.md#gates
seq: 5
created: 2026-12-07T18:47Z
---

The director, 2026-12-07: "do one final pre-release pass. make sure the skill
is up to date, we've got valid adoption and up to date migration info, the
release notes read right, the readme is aligned with the release notes, and
we don't have anything red on github. and anything else you think would be
good in a pre-flight checklist for us. this should be a repeatable process."

Two deliverables:

1. `scripts/preflight.sh` — the pass as one command. It runs every check a
   machine can make that the gate cannot (the gate has no network, one
   version and one repo): the tree and the store are ready for
   `cut-release.sh`, the notes for the next version exist and name every verb
   and flag new since the last tag, the release assets the hook and the
   install text fetch are the ones `release.yml` builds, GitHub is green
   (workflow runs, the latest release, alerts), and the candidate binary
   reads each adopter's store as the release they pin does. It exits
   non-zero on a failed check, and ends by printing the checks that want a
   reader: the notes' prose, the README against the notes, the skill's
   adoption and migration references.
2. The pass itself, run for v0.6.0: every finding fixed here or put to the
   director. The script never cuts, tags or pushes.

Each check is watched failing on a deliberate break before it is trusted.
`CLAUDE.md` names the script under Gates in the same commit.

## log
- 2026-12-07T18:47Z created
- 2026-12-07T18:47Z open→doing — claimed by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T19:10Z doing→done — verify exit 0 @ e7d12e3+25

## comments
- 2026-12-07T19:10Z [claude (b06621e2-549b-4bb4-a808-b51e36e0360d)] The pass ran whole for v0.6.0 on 2026-12-07 at e7d12e3 plus this task's files: 30 checks pass, the gate among them (`verify_meshwork: ALL SECTIONS PASS`), and 3 fail. Every `fail` in `scripts/preflight.sh` was watched failing on a deliberate break in a scratch clone before it was trusted (a broken tree, notes, hook, workflow and store; a stub `gh` reporting a red GitHub; stub builds and a stub last release); the unbroken clone passed every check that ran.
  
  What fails, and whose it is:
  - The tree is not clean, and `cut-release.sh` refuses one. Not this task's: `docs/pending/SPIKE-prioritization-rubric.md` and `scripts/rubric/` (the director's own work, by the handoff on mw-jk067tk), and the citation-pins design's files (`docs/pending/PROPOSAL-citation-pins.md`, `scripts/pins/`, the archived mw-0dfe59x), which the tracked `docs/pending/README.md` already indexes. Left as found. The director commits or sets them aside before the cut.
  - The notes are not committed as they read: this task changed one line, uncommitted for the director. The `asks` transcript showed a comment by a bare `[claude]`; a session writes `[claude (<session id>)]`, so the line now reads as the README's do.
  - GitHub has never built this code: main there is 189 commits behind. The tag build would be its first compile on Linux and Windows, with `-D warnings` now in `.cargo/config.toml`, and `release.yml` publishes the release before it compiles. Pushing is the director's.
  
  What was fixed here:
  - `release.yml` and `warm-cache.yml` cached nothing a build could reuse. `.cargo/config.toml` moved cargo's intermediates to `~/.cargo/build`, and the cache action saves `~/.cargo/registry`, `~/.cargo/git` and `target/` (read in its `src/config.ts` at the pinned commit). Both now pass `cache-directories: ~/.cargo/build`. Unproven until a run on GitHub: a tag build after a warm run should take about 3 minutes, as v0.5.2's did, and not the 22 that v0.5.3's cold one took.
  - `warm-cache.yml` takes `workflow_dispatch`, so main can be built on every target before a tag whether or not the push touched `Cargo.toml`.
  - `install.md` said the hook fetches the binary when absent. It also fetches when the file there does not run.
  
  What a reader checked: every claim and transcript in the notes was run on this build in scratch stores and held, apart from the author above. The README carries each change the notes lead with, and its counts hold (7 tables, 14 views). `install.md`'s and the README's install text ran as written against the published v0.5.3; `adopt.md`'s archive command is the one `import todo` prints; `migrate.md`'s yield wording is the hook's. Fixes since v0.5.3 that the notes leave out, the director's call: a flag value carrying YAML syntax wrote a task file that did not parse (`add`), `close --waive` checked its reason after writing, a ref under a repo's former name did not resolve in the portfolio.
