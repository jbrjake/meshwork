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
  
  After those (78ff9b40), the session boundary was dropped. The owner
  read the draft notes' sentence that the line is 750,000 tokens for every
  project and asked for a per-project setting. Two cuts landed and he
  rejected each in session: 7b7d893 read the key with sed in the hook,
  46ea067 had the binary parse it and the hook ask the shim. Then he
  ruled out the ground under both: the transcript is not to be relied on,
  nothing in meshwork may depend on Claude Code, and a command run in a
  session's shell is handed no context size (the harness's raw docs were
  searched: only the status line command, two hook events that do not
  fire at a close or a start, and an SDK host are told it). His words:
  "drop the feature entirely." The four commits that made the feature
  (d77cb27, e07fc06, 7b7d893, 46ea067; none in a release) are reverted.
  There is no boundary hook, no landing checklist, no `[session]` table,
  and no `session` object in `ready --json`.
  
  He kept the rule, told and not enforced: "agents need to be mindful on
  their own of context limits … and start wrapping up when they hit
  75%".
  `prime`'s footer ends on a third line that says so, the skill's rules
  end on the same, and CLAUDE.md's session ritual has it as step 5. The
  words are his, swapped in for the session's first wording: "mind your
  context: at 75% of the window, don't start new tasks; start wrapping up
  to hand off to a new session". They are loose about what wrapping up is
  on purpose, in his words so that the guidance is less likely to be used
  "as an excuse to close a task prematurely": nothing written about this
  rule tells a session to close what it holds.
  `search "keep its rule"` finds the task; its body carries his words.
  Do not build or propose anything that measures a session's context: the
  case study's items 19 and 20 still read as open ideas and are not.
  
  The owner asked session 408f420b for release notes, drafted and left
  uncommitted: docs/release-notes/RELEASE-NOTES-v0.6.0.md is that draft,
  his to revise and to commit. Every sample in it is pasted from a scratch
  run, and its fixes list names both fixes above. Its section on the
  session boundary describes a hook that no longer exists, and it says
  nothing of `prime`'s third footer line. The owner said in session
  (78ff9b40) that he updates the draft himself: no session edits it. The
  version in its name is the drafting session's guess. The number and the
  cut are the owner's.
  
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
  and scripts/rubric/, the rubric spike; and README.md, with the two
  lines the owner asked for.
  
  The footer, for whoever touches it next (src/cli/prime.rs FOOTER,
  e2e::prime_footer_rules, e2e::prime_footer_names_skill):
  - The README pastes the footer's first two lines twice. Their bytes do
  not change without the owner; new words go on a line of their own, which
  the replay lets a transcript omit.
  - The owner asked in session (78ff9b40) for the third line in the
  README, and it is under both pastes of the footer. That edit to
  README.md is uncommitted and his to review and commit: no session
  commits it, and no session writes to the file again unasked.
  - The footer's bytes are reserved outside the 6KB budget's cuts, so a
  longer footer is taken from every store's digest.
  
  Rules sessions dc0fa9eb, 408f420b and 78ff9b40 paid for:
  - A setting in a structured file is read by that format's parser, and
  every way it can fail to take effect is refused or said before the work
  is reported. A limit written into the summary ("ignored without a
  warning", "a guard would catch that") is the defect, not a disclosure.
  - The binary reads nothing of the harness that runs it: no environment
  variable of Claude Code's, no path under its config directory, no
  transcript. Ask before designing anything that needs a fact only the
  harness has.
  - Before anything calls a verb as a read, check that it is one: `prime`
  moves the upstream bookmark (src/upstream.rs write_seen); `ready` and
  `q` write nothing.
  - `git revert --no-commit <newest> … <oldest>` then `git revert
  --quit`
  removes a feature that came in over several commits and leaves what
  other commits did to the same files; `git diff <first>^ -- <files>`
  shows what is left.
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
- 2026-12-03T14:51Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T15:11Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T15:20Z handoff by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)

## comments
- 2026-08-14T12:45Z [claude (session_016iEafFdzwyKAtsU3AEMhaU)] Owner ruling 2026-08-14: GitHub mirror work (all of M3, PLAN 3.1-3.5) deferred indefinitely — deprioritized to seq 900-940, relative order preserved. Not dropped: the requirements (MW-H*) stand, but no session should pick these up until the owner re-prioritizes. Skill/verify/M4 work proceeds ahead of them.
