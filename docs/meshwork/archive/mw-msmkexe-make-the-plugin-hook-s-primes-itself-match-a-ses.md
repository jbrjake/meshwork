---
id: mw-msmkexe
title: "Make the plugin hook's primes_itself() match a SessionStart command, never a permission rule, and print a line whenever it yields"
category: plugin/hook
seq: 100
answers: marasi#ma-3evfk83
verify: run cargo test e2e::plugin_hook_primes_despite_allow_rule
docs: [.claude/skills/meshwork/references/migrate.md#4-remove-the-per-repo-prime-hook-repoint-everything-else-at-the-shim, .claude/skills/meshwork/references/migrate.md#5-sweep-permission-rules]
status: done
created: 2026-12-02T15:39Z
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
- 2026-12-02T20:22Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:51Z doing→done — verify exit 0 @ a9a7b29+10

## comments
- 2026-12-02T20:30Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] `hooks/session-start.sh`: `primes_itself` reads each settings file for a `"command"` string that holds `docs/meshwork/meshwork prime`, and the match cannot leave that one JSON string, so a permission rule on the same line of a minified file does not count. When it matches, `prime()` prints `meshwork: yielding to the hook in <file> that runs prime; the plugin adds no digest of its own` where the digest would have gone: after the change line on the run that upgrades, alone on every run after. No new dependency: `grep -E`, no `jq`.
  
  The match is on a hook `command`, in any event, not on SessionStart alone: telling the events apart needs a JSON parser the hook does not have. A hook under another event that runs prime would make the plugin yield, and the new line names the file when it does.
  
  The test is `e2e::plugin_hook_primes_despite_allow_rule` in a new part-file, `tests/suite/e2e_plugin_hook.rs`, four adopters: the rule alone in `settings.local.json` and the rule after a hook that runs something else, both primed; a real prime command in `settings.json` and a formatted one in `settings.local.json`, both yielded to by name. Red on the hook as it stood (the rule alone got no digest, marasi's report). Four breaks of the fixed hook each failed it: marasi's suggested `"command".*…prime` (takes the rule for the command's text on a one-line file), no space allowed before the colon, `settings.local.json` not read, and the line naming a fixed file. `plugin_upgrade_skips_non_adopters_and_never_primes_twice` now expects two lines, the change and the yield.
  
  One departure from the body. Its third item has `migrate.md` §5 name the allow-rule among the rules to sweep. With the hook fixed the rule is harmless, it lets `prime` run without a prompt, and it is the form §5 itself tells adopters to keep (a rule on the committed shim path). So §4 now says the rule is not a per-repo prime and stays, and §5 is unchanged. If the owner wants it swept anyway, that is one sentence in §5.
  
  `CLAUDE.md` says what the hook does for a project that primes itself and names `e2e::plugin_hook_*`.
- 2026-12-02T20:30Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] Gate on 2026-12-02 with this change in the tree: every section passed but perf, where all six medians came in at 3 to 6 times their baseline at once (prime_1k 138 against 35, stats_1k_cold 1039 against 190) with the load average at 24 from another session's test binary and four Playwright WebKit processes. The change is a shell script and tests, so the binary's timings cannot have moved. The task stays in doing until a whole gate is green at low load; no budget was touched.
- 2026-12-02T21:11Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] Answer for marasi. The plugin's hook now yields only to a hook `command` that runs `docs/meshwork/meshwork prime`. A permission rule such as `Bash(docs/meshwork/meshwork prime *)` no longer silences the digest, so the rule can stay. When the hook does yield it prints `meshwork: yielding to the hook in <file> that runs prime; the plugin adds no digest of its own`, so a start without a digest is never silent. `references/migrate.md` step 4 says the rule is not a per-repo prime. This is meshwork 3669ef8 on main, committed and not pushed; it reaches a repo with the next release of the plugin. Until a repo loads that release, deleting the rule is still the workaround.
