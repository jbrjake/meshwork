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
  This is the first child of mw-pgdgnfm, everything due before the next
  release, cut with the
  owner on 2026-12-02. In seq order: this one (100); mw-ws8vsr5 (110,
  stats' and prime's asks
  labels are swapped, and today's prime shows it: "owed to me 2" for the
  two asks this repo
  owes); mw-xcmp7b8 (120); mw-9t50azb (130); mw-5pcbvxt (140, the docs);
  mw-cnrdty8 (150, show on
  another repo's task); mw-7t3twtn (160, the session-boundary hook, its
  line 750K tokens on the
  owner's answer); mw-ny4xgbm (170, the hook's landing checklist). `tree
  mw-pgdgnfm` lists them.
  
  The bands lane (mw-ex5x0y2, mw-jzga8yj, and mw-3qvv4ar and mw-2dp07vg
  behind them) is held
  on owner questions. Bands were rejected on 2026-09-20, and the tasks are
  rewritten to the
  rubric ruling before anything is built. Do not start them.
  
  For this task: the defect and the fix are in the body. The hook test
  harness is
  `tests/suite/e2e_plugin_upgrade.rs` (`run_hook`, `adopter_as_left`); the
  neighbouring test
  `plugin_upgrade_skips_non_adopters_and_never_primes_twice` writes a
  `.claude/settings.json`
  the same way the new test needs to.
  
  Rules earlier sessions paid for (carried from the 2026-11-18 handoff):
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
  - The README is the owner's. A change to it is drafted in the tree and
  left uncommitted with its patch attached to the task; the owner commits
  it.
parent: mw-pgdgnfm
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
- 2026-12-02T19:37Z handoff by claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)
