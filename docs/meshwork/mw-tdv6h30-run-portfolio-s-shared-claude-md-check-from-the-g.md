---
id: mw-tdv6h30
title: Run portfolio's shared CLAUDE.md check from the gate and retire the Rust copy
category: meta/claude-md
seq: 310
needs: [mw-9g064kv]
verify: "all(lacks tests/suite/arch.rs claude_md_names_every_shipped_artifact, contains verify_meshwork.sh claude_md_names_every_shipped_artifact)"
docs: [CLAUDE.md#the-rest-of-the-tree, verify_meshwork.sh]
status: open
created: 2026-09-30T13:51Z
handoff: | # 2026-12-28T15:05Z claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)
  From a read of this task and no work yet. The first thing to settle is
  what the gate does in a clone with no `../portfolio` beside it: the gate
  runs with no network, so the script is there or it is not.
  
  - Its need is closed:
  `../portfolio/tools/claude_md_names_every_shipped_artifact.py`
  exists, is run from a repo's root, and takes `--exempt-file <path>`. Its
  docstring lists what it holds and what it exempts; portfolio's CLAUDE.md
  describes it.
  - What goes: `claude_md_names_every_shipped_artifact` in
  `tests/suite/arch.rs` (line 537). What comes: a call from
  `verify_meshwork.sh`. The last line of CLAUDE.md's hard boundaries names
  the Rust test and moves to the script in the same commit.
  - Both the test and the script say they hold top-level entries, the
  plugin manifest, the skill directory and each workflow: compare them
  before the test goes.
  - The verify is two greps: `lacks tests/suite/arch.rs <the name>` and
  `contains verify_meshwork.sh <the name>`. A comment that names the old
  test in `arch.rs` keeps it red.
  
  The rename to director is done: its umbrella and three children are
  closed (`prime` lists the last two under recently done), and the scripts
  and plans say director. The last child's closing comment lists what
  changed, what was left by its sense, and what was proven. For a session
  that renames a word again: a read-only pass printed every line with its
  context, each was judged by its sense, and `scripts/batch_edit.py`
  applied narrow literals with counts. The miners are checked by running
  them on the transcript archive
  (`CLAUDE_PROJECTS=~/Documents/claude-transcript-archive/projects`)
  before
  and after and comparing the outputs; never run `mine_cost.py --write`,
  which replaces the dated `docs/archive/cost-baseline.md`.
  
  Carried from the handoff before this one, and not checked again by this
  session:
  
  - A file under `docs/meshwork/.cache/` that git tracks is refused
  (`provenance::clone_own`, lint's `cache-tracked`). A test that
  hand-builds a store and runs `git add -A` needs the `.cache/.gitignore`
  that `init` writes.
  - Every spawn of a verify goes through `src/supervise.rs`, in a process
  group of its own. A test that builds the binary's command without
  `meshwork()` must scrub `MESHWORK_RUNNER` itself.
  - Two `cfg(not(unix))` arms have never been compiled for Windows
  (`provenance.rs`, `supervise.rs`). The pre-release pass's build of HEAD
  on
  every target is where they first are.
  - Nothing in `docs/pending/CASE-STUDY-sessions-on-0.6.md` §8 beyond the
  three fixes of 2026-12-24 is ruled: file and build none of it.
  - A push goes over https with gh's sign-in when the ssh agent holds no
  key: `git -c url."https://github.com/".insteadOf="git@github.com:" -c
  credential.helper= -c credential.helper='!gh auth git-credential' push
  origin main`. A push that touches no Cargo file starts no build;
  `gh workflow run warm-cache --ref main` builds main on every target.
  
  main is ahead of upstream and not pushed.
---
Once portfolio ships the check (the ask this task needs), meshwork's gate
calls that script and `arch::claude_md_names_every_shipped_artifact` in
tests/suite/arch.rs goes, so the behavior has one implementation. The
CLAUDE.md Hard boundaries line that names the Rust test moves to naming the
script; same commit.

## log
- 2026-09-30T13:51Z created
- 2026-12-28T15:04Z handoff by claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)
- 2026-12-28T15:04Z handoff by claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)
- 2026-12-28T15:05Z handoff by claude (4b5b0e8f-399a-4068-a631-f3396d1a3046)
