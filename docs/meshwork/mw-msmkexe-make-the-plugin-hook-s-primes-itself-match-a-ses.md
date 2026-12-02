---
id: mw-msmkexe
title: "Make the plugin hook's primes_itself() match a SessionStart command, never a permission rule, and print a line whenever it yields"
category: plugin/hook
seq: 100
answers: marasi#ma-3evfk83
verify: run cargo test e2e::plugin_hook_primes_despite_allow_rule
docs: [.claude/skills/meshwork/references/migrate.md#4-remove-the-per-repo-prime-hook-repoint-everything-else-at-the-shim, .claude/skills/meshwork/references/migrate.md#5-sweep-permission-rules]
status: open
created: 2026-12-02T15:39Z
handoff: |
  The queue was re-cut with the owner on 2026-12-02. The bug fixes go
  before a release, in this order: this one (seq 100), then mw-ws8vsr5
  (110, stats' and prime's asks labels are swapped; prime shows it, "owed
  to me" counting the asks this repo owes), mw-xcmp7b8 (120) and
  mw-9t50azb (130). After them come three features the owner ruled in that
  day: mw-cnrdty8 (150, show on another repo's task), mw-7t3twtn (160, the
  session-boundary hook, held on the owner's threshold question) and
  mw-ny4xgbm (170, its landing checklist).
  
  The bands lane (mw-ex5x0y2, mw-jzga8yj, and mw-3qvv4ar and mw-2dp07vg
  behind them) is held on owner questions. Bands were rejected on
  2026-09-20, and the tasks are rewritten to the rubric ruling before
  anything is built. Do not start them.
  
  A later session that day did one thing, by the owner's scope: it
  answered jbrubin-net#jb-ksqy9e6. The notes story now opens each session
  on its prompt and has notes-1 read the report and both logs before it
  files; `docs/PLAN-demo-notes.md` says so (32aa160). The story's own
  change is meshwork-demo-notes-portfolio 0b4790b, committed in
  `../meshwork-demo-notes-portfolio` and not pushed. Asked in that session
  whether to push it, the owner said: "assume the request is answered by
  committing locally. getting the tape is the other project's problem." So
  the push is not this repo's to make. A defect found on the way is filed
  under meta/demo at seq 320: a re-record of the story would drop the MIT
  license from the app and the library. The three questions prime leads
  with were not put to the owner in that session, because he limited it to
  the one request; they come first in the next.
  
  Uncommitted in the tree and not this lane's:
  `docs/SPIKE-prioritization-rubric.md` and `scripts/rubric/`, the rubric
  spike the bands questions point at.
  
  For this task: the defect and the fix are in the body. The hook test
  harness is `tests/suite/e2e_plugin_upgrade.rs` (`run_hook`,
  `adopter_as_left`); the neighbouring test
  `plugin_upgrade_skips_non_adopters_and_never_primes_twice` writes a
  `.claude/settings.json` the same way the new test needs to.
  
  Rules earlier sessions paid for:
  - clippy holds every function to 100 lines, tests included, and the
  suite carries no `allow`. `cli::prime::run` sits at 99: a line added
  there needs one moved out. `push_str(&format!(…))` is refused; build
  the string in one `format!` or a fold.
  - The e2e part-files are `include!`d into one module, so a helper's name
  is global: prefix it with the file's topic.
  - A new model module goes in `MODEL_MODULES` in `tests/suite/arch.rs`.
  `ParsedTask::Valid` holds a `Box<Task>`.
  - Run every sentence the skill teaches, verbatim, before committing it.
  The engine refuses a minute stamp (`2026-11-18T12:00Z`) as a timestamp
  literal; text columns in the stamp's own form compare fine.
  - A test that passes on its first run proves little. Break the code one
  line at a time and watch a named test fail: a short script taking a JSON
  table of `[name, file, old, new]`, running the filter once per row and
  restoring the file, does twelve in about ten minutes. It rebuilds
  `target/debug/meshwork` broken, so `cargo build` before the shim is used
  again.
  - `portfolio q`, `portfolio stats` and `portfolio search` are pure
  reads; `portfolio ready`, `next` and `seq` prune `sequence.md`.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log`, and edit no source file while it runs. A
  §7 failure with every median doubled is another session compiling:
  check `uptime` and `pgrep -fl rustc`, and run the whole gate again when
  the load is under 8.
  - prime runs within 120 bytes of its 6,144-byte budget in gate §8.
  After a store edit that changes what prime prints,
  `docs/meshwork/meshwork prime | wc -c` before the gate.
  - A verify's literal is one token, and `all(…)` splits on every comma,
  so a phrase or anything with a comma goes in as a `/regex/` with no
  comma in it. A verify path cannot leave the repo: work done in a sibling
  closes on a file here that states it.
  - The README is the owner's. A change to it is drafted in the tree and
  left uncommitted with its patch attached to the task; the owner commits
  it.
---
Answers marasi's ask `marasi#ma-3evfk83`. A pre-release bug fix: the owner, 2026-12-02, in
session: "those bug fixes need to be prioritized before a release."

The defect, in `hooks/session-start.sh` at HEAD (unchanged since v0.5.3):

```sh
primes_itself() {
  grep -qs 'docs/meshwork/meshwork prime' \
    "$project/.claude/settings.json" "$project/.claude/settings.local.json"
}
```

That string is also the body of an ordinary allow-rule, `"Bash(docs/meshwork/meshwork prime *)"`,
which sessions have written into the gitignored `.claude/settings.local.json` of several repos
(marasi, leras, sazed, marasi-applied-r-and-d and oreseur, per the ask). When the rule is there the
hook takes the project for one that primes itself and prints nothing, so a migrated repo starts
its sessions with no digest and no word about why. marasi reproduced it on 2026-10-06: one empty
line with the rule present, the 46-line digest with it deleted.

The work:

1. `primes_itself` matches a SessionStart hook's `command`, never a permission rule. The ask
   suggests requiring the string on a `"command"` line; read the settings as JSON if `jq` or the
   binary can do it without a new dependency.
2. Whenever the hook yields to a per-repo prime, it prints one line naming the file it matched,
   so an empty start is never silent.
3. `references/migrate.md` §5 names this allow-rule among the rules to sweep.

The test sits beside `plugin_upgrade_skips_non_adopters_and_never_primes_twice` in
`tests/suite/e2e_plugin_upgrade.rs` (`run_hook`, `adopter_as_left`): an adopter whose
`settings.local.json` holds only the allow-rule gets the digest, and one whose `settings.json`
holds a real SessionStart command gets the change line and the new "yielding to" line.

marasi closes its own ask on a dated "meshwork answered" line in its file; that edit is marasi's.

## log
- 2026-12-02T15:39Z created
- 2026-12-02T15:39Z handoff by claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)
- 2026-12-02T15:40Z handoff by claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)
- 2026-12-02T16:59Z handoff by claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)
- 2026-12-02T16:59Z handoff by claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)
