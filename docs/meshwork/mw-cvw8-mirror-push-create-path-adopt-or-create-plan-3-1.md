---
id: mw-cvw8
title: "mirror push create path: adopt-or-create (PLAN 3.1)"
status: open
category: plan/m3
needs: [mw-9zrd, mw-pvfrpd4]
verify: run cargo test e2e::mirror_create
seq: 900
docs:
  - docs/REQUIREMENTS-meshwork.md#§-h-github-push   # MW-H1, MW-H3
  - docs/DESIGN-meshwork.md#§-8-github-push
created: 2026-08-05
handoff: |
  Where the pre-release umbrella stands after the session of 2026-12-02
  (dc0fa9eb): thirteen of its fourteen children are closed, each on a
  green gate (`search "Land what is due"` finds it, `tree` lists them).
  This session closed the session-boundary hook, its landing checklist,
  and the notes demo's three: the license step, the held task, the
  once-over. The one child left is the README task, which `blocked` lists
  with the question it carries. It is not yours to move: README.md is
  modified and uncommitted, and stays so until its reviewer commits it.
  Do not commit it, do not discard it, and commit with pathspecs so it
  never rides along. Once it is committed: reopen, close, then the
  umbrella.
  
  Nothing was pushed in any repo. meshwork-demo-notes-portfolio's main is
  five ahead of origin (f1a60cf, 23e0b28, e94bd04 are this session's).
  The public story changes only when it is recorded again and pushed, and
  that is the owner's: never propose a force push or a re-record. Two
  asks from jbrubin-net close on its side once it reads or captures the
  new story; `asks` shows both as answered.
  
  prime leads with three questions for the owner: the rubric that
  replaces bands, what survives of decay and WIP, and the name of the
  public repo meshwork-demo-notes-cli.
  
  Also uncommitted and not this lane's:
  docs/SPIKE-prioritization-rubric.md
  and scripts/rubric/, the rubric spike.
  
  The hook, for whoever touches it next (hooks/session-boundary.sh,
  e2e::plugin_hook_session_boundary_*,
  e2e::plugin_hook_landing_checklist_*):
  - It is not live in this repo's sessions until a release: the installed
  plugin is the released tree.
  - The gate cannot run Claude Code. CLAUDE.md has the recipe for checking
  what the harness sends and honors: a scratch copy of the plugin with
  `line` lowered, `claude -p --plugin-dir`, about fifty cents a run.
  - It has not run on Linux. macOS /bin/sh and dash with BSD tools only.
  
  Rules this session paid for:
  - The Claude shell's `grep` is ugrep. A script that passes when typed
  can fail under /bin/sh with /usr/bin/grep (BSD caps an interval at
  255). Trust the Rust tests, which spawn the script, not a pasted
  pipeline.
  - A test that passes first time proves little. A short script that
  takes rows of [name, old, new], rewrites one file, runs one cargo test
  filter per row and restores the file took 34 breaks of the hook in a
  minute; a shell script needs no rebuild between rows.
  - Never edit a bash script while it runs: bash reads it as it goes.
  story/replay.sh runs for two minutes.
  - A background command's exit code is its last pipe stage's. Have the
  gate write `gate exit=$?` to its log and read that line.
  - The demo repos pin 0.5.2; `story/replay.sh --from ~/Documents/code`
  is the proof that pushes nothing, and `search record-probe` finds the
  script that proves `--record` on scratch bare remotes.
  - Carried: one gate per task and close on it; edit no source and write
  no store file while the gate runs; `git commit -F <file>` with
  explicit pathspecs; clippy holds every function to 100 lines.
  
  For this task, nothing was done this session. Its own brief, carried as
  it was written when M3 opened:
  
  M3 opens here; M2 closed 2026-08-13 (portfolio live:
  sazed+leras+meshwork
  registered at ~/Documents/code/portfolio, remote
  jbrjake/meshwork-portfolio,
  first real edge leras#le-qfg98a0 needs sazed#sa-87jpgw8). Read DESIGN
  §8
  whole before code: branch guard already landed (mw-pvfrpd4); create path
  =
  marker search first (adopt, never duplicate), then create with labels +
  task-ID marker + backlink, relationships only where gh supports
  creation.
  Zero network (MW-J6): everything drives the stub gh in tests/bin/ —
  extend
  the stub's .calls ledger, never hit GitHub. Verify is the re-armed
  observed-pass form (mw-yj2fq9x swept the whole store 2026-08-13): the
  test
  must exist AND pass ≥1 — it correctly exits 1 today. Expect
  --approve on
  close; the sweep re-armed the approval ledger.
---

## log
- 2026-08-05 created
- 2026-12-02T22:40Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:41Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:41Z handoff by claude (dc0fa9eb-610a-4519-b301-0007913eee60)

## comments
- 2026-08-14T12:45Z [claude (session_016iEafFdzwyKAtsU3AEMhaU)] Owner ruling 2026-08-14: GitHub mirror work (all of M3, PLAN 3.1-3.5) deferred indefinitely — deprioritized to seq 900-940, relative order preserved. Not dropped: the requirements (MW-H*) stand, but no session should pick these up until the owner re-prioritizes. Skill/verify/M4 work proceeds ahead of them.
