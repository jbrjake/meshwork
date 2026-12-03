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
  Where the pre-release work stands after the sessions of 2026-12-02.
  
  The umbrella (89875b2a) is closed, with all fourteen of its children,
  each on a green gate (`search "Land what is due"` finds it, `tree` lists
  them). The last child was the README task. The owner reviewed the draft,
  rewrote the sentence under the lint fence, and said in session to close
  it out; README.md is committed as bb7b758 and the gate ran over that
  commit.
  
  After it (408f420b), the owner said in session that two defects found
  while checking the release needed fixing, and both landed, each on its
  own green gate: `q` rebuilds the refusal of a subquery that reads a
  name from the query around it (74e5219), and `prime`'s headline says
  `no tasks` for a store that holds none (0a4161d). `search "refused
  subquery"` and `search "headline words"` find their tasks.
  
  After those (78ff9b40), the owner read the draft notes' sentence that
  the boundary line is 750,000 tokens for every project, called it bad,
  and said in session to make it a per-project setting in the .toml. The
  first cut (7b7d893) had the hook read the key with sed. The owner
  rejected it in session as unacceptable: it ignored every TOML spelling
  but one, and said nothing when it did. 46ea067 replaced it on a green
  gate. The binary is the one reader of
  `[session] handoff_above_tokens` and parses it as TOML; a value that is
  no count of tokens stops the store loading; a line written where nothing
  reads it is the lint error `config-unknown-key`; `ready --json` carries
  the line (`data.session`), and the hook asks the project's shim for it
  and says so when it gets no answer. A store that names no line draws
  750,000. `search handoff_above_tokens` finds both tasks, and the second
  one's comment lists what the work found.
  
  The owner asked session 408f420b for release notes, drafted and left
  uncommitted: docs/release-notes/RELEASE-NOTES-v0.6.0.md is that draft,
  his to revise and to commit. Every sample in it is pasted from a scratch
  run, and its fixes list names both fixes above. Its sentence on the
  line ("750,000 tokens for every project, so it only comes up on a
  1M-context model") is no longer true of HEAD, and the owner said in
  session (78ff9b40) that he updates the draft himself: no session edits
  it. It says nothing yet of the config key, the refusal, the lint error
  or what the hook says of a line it cannot read. The version in its name
  is the drafting session's guess. The number and the cut are the
  owner's.
  
  Nothing is pushed. meshwork's main is ahead of origin, and
  meshwork-demo-notes-portfolio's main is five ahead of origin (f1a60cf,
  23e0b28, e94bd04 are session dc0fa9eb's).
  The public story changes only when it is recorded again and pushed, and
  that is the owner's: never propose a force push or a re-record. Two
  asks from jbrubin-net close on its side once it reads or captures the
  new story; `asks` shows both as answered.
  
  prime leads with three questions for the owner: the rubric that
  replaces bands, what survives of decay and WIP, and the name of the
  public repo meshwork-demo-notes-cli. They were put to him again on
  2026-12-02 (408f420b, and 78ff9b40's first closing message) and had no
  answer when this was written.
  
  Also uncommitted and not this lane's:
  docs/SPIKE-prioritization-rubric.md
  and scripts/rubric/, the rubric spike.
  
  The hook, for whoever touches it next (hooks/session-boundary.sh,
  e2e::plugin_hook_session_boundary_*,
  e2e::plugin_hook_landing_checklist_*):
  - It is not live in this repo's sessions until a release: the installed
  plugin is the released tree, and that tree draws 750,000 whatever a
  config says. A plugin older than the key is the one case nothing can
  call out.
  - The gate cannot run Claude Code. CLAUDE.md has the recipe for checking
  what the harness sends and honors: a scratch copy of the plugin,
  `claude -p --plugin-dir`, in a scratch store whose shim runs the build
  under test and whose config.toml sets the line low; about fifty cents a
  run. The recipe has not been run since the line moved into the config;
  the tests hold what the script reads and says.
  - It has not run on Linux. macOS /bin/sh, dash and bash with BSD tools
  only. This machine has no GNU sed or grep, and its Docker daemon was
  down.
  - The hook never opens the config and never runs `prime`: prime's
  upstream look moves a bookmark (src/upstream.rs write_seen), so a hook
  that ran it would spend a session's look. It runs `ready --json` once
  at every close and start that has a usage record, which is about half a
  second on this repo's debug build and tens of milliseconds on a release
  binary.
  - A table and its key both misspelled (`[sesion] handoff_above_token`)
  is caught by nothing: no reader may fail on a key it does not know, and
  an error on a guess at intent is one some store could not clear.
  - `fixtures/golden/ready-alpha.json` pins `ready --json` byte for byte:
  a field added there fails e2e::ready_golden until
  `MESHWORK_BLESS=1 cargo test e2e::ready_golden` and a read of the diff.
  
  Rules sessions dc0fa9eb, 408f420b and 78ff9b40 paid for:
  - A setting in a structured file is read by that format's parser, and
  every way it can fail to take effect is refused or said before the work
  is reported. A limit written into the summary ("ignored without a
  warning", "a guard would catch that") is the defect, not a disclosure.
  - Before a hook calls a verb, read whether the verb writes: grep the
  verb's path for fs::write. CLAUDE.md said ready and q are reads; nothing
  said prime was not.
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
  - A task blocked with --reason holds no question, so `reopen --answer`
  refuses it: plain `reopen`, then a comment quoting the owner.
  - What a release did wrong is read off the release binary, not a commit
  message: ~/.meshwork/versions/<tag>/meshwork and the build, the same
  commands, in a scratch store. One commit said a query "matched every
  task" where the release refused it. And a defect found that way is
  fixed or put to the owner as a defect, never listed as an aside.
  
  For this task, nothing was done in these sessions. Its own brief,
  carried as it was written when M3 opened:
  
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
- 2026-12-03T03:19Z handoff by claude (89875b2a-a162-4afc-a61f-27df22b24db1)
- 2026-12-03T04:04Z handoff by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:05Z handoff by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:40Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T05:12Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)

## comments
- 2026-08-14T12:45Z [claude (session_016iEafFdzwyKAtsU3AEMhaU)] Owner ruling 2026-08-14: GitHub mirror work (all of M3, PLAN 3.1-3.5) deferred indefinitely — deprioritized to seq 900-940, relative order preserved. Not dropped: the requirements (MW-H*) stand, but no session should pick these up until the owner re-prioritizes. Skill/verify/M4 work proceeds ahead of them.
