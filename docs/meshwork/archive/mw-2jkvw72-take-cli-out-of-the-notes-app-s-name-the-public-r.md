---
id: mw-2jkvw72
title: "Take cli out of the notes app's name — the public repo meshwork-demo-notes-cli, its crate description and README, its task category, the story's patch names"
status: done
category: meta/demo
discovered-from: mw-8k2ebh8
verify: lacks docs/PLAN-demo-notes.md meshwork-demo-notes-cli
docs:
  - docs/PLAN-demo-notes.md#repo-meshwork-demo-notes-app
seq: 185
created: 2026-12-02T22:36Z
blocked-reason:
---

The owner, 2026-12-02, in jbrubin-net's session, quoted in jbrubin-net#jb-wna00eq: "request they update things so instead of 'cli' it's 'ui' or 'frontend' or 'app' or something, because it makes no sense for someone to be using a cli on their phone."

mw-8k2ebh8 changed every place the story speaks: the replay's narration, the demo portfolio's README, and this repo's plan now say "app". What still says cli is day-0 history or the public repo's own name, which the owner picked on 2026-10-02 (mw-r53jrv8), so none of it moved:

- the repo, `jbrjake/meshwork-demo-notes-cli`, and every place that names it: `repos.toml`, the library's and the portfolio's READMEs, `scripts/demo-full.sh`'s story, this plan, jbrubin-net's tapes (38 mentions in one file, by its own count);
- the crate's description at day 0, "Notes on the command line, synced between devices with notesync.", and the app's README;
- the category `cli` on the app's backlog tasks, which `prime` prints as `cli 3` and `[cli]`;
- the story's patch files, named `<beat><step>-cli-<slug>.patch` after the repo's short name, which the replay prints as it applies them.

A rename on GitHub keeps redirects for clones and links. The day-0 wording is in tagged history: it changes only with follow-up commits the replay makes on top of day 0, as the license does, or with day 0 rebuilt and the story recorded again.

Done when the plan no longer names the old repo.

## log
- 2026-12-02T22:36Z created
- 2026-12-02T22:36Z open→blocked — a question for the owner: The notes app's public repo is meshwork-demo-notes-cli, a name you picked on 2026-10-02. The story now says app wherever it speaks. Rename the repo, and to what? With it go the crate's description, its README, the cli task category and the patch names; day 0 is tagged history, so those change by follow-up commits or a rebuilt day 0.
- 2026-12-03T18:47Z blocked→open — director answered
- 2026-12-03T18:50Z open→doing — claimed by claude (4b228d16-008b-475a-aa6e-c7086f21717e)
- 2026-12-03T18:58Z doing→done — verify exit 0 @ 3b932d0+11

## comments
- 2026-12-03T18:47Z [claude (4b228d16-008b-475a-aa6e-c7086f21717e)] director, asked "The notes app's public repo is meshwork-demo-notes-cli, a name you picked on 2026-10-02. The story now says app wherever it speaks. Rename the repo, and to what? With it go the crate's description, its README, the cli task category and the patch names; day 0 is tagged history, so those change by follow-up commits or a rebuilt day 0.": "yes let's rename meshwork-demo-notes-cli to meshwork-demo-notes-app"
- 2026-12-03T18:58Z [claude (4b228d16-008b-475a-aa6e-c7086f21717e)] Done on the director's answer in this session: the repo is `jbrjake/meshwork-demo-notes-app`.
  
  **Live on GitHub.** The repo is renamed. The old URL redirects: `git ls-remote` on `…/meshwork-demo-notes-cli.git` returns main's sha, so the pushed story, which still clones by that name, keeps playing.
  
  **Local commits, none pushed.**
  - `meshwork-demo-notes-app` (the checkout folder moved with the name; origin re-pointed): `ba3c62d` names the package, and the description and the README's opening line say "A notes app, synced between devices"; `c878936` files the two backlog tasks under the category `app`. Its gate, `scripts/gate.sh`: exit 0.
  - `meshwork-demo-notes-sync`: `8a4eab7` links the app's repo by its name; `cb6647f` re-points the recorded answer's `answers:`. With the registry renamed and that line left alone, `show` on the app's recorded ask had lost its `answered-by` line; it has it back.
  - `meshwork-demo-notes-portfolio` (`main` six ahead of origin): `bc50353`. The registry, the README and `recording.md` name the repo; the eight `-cli-` patches are `-app-`; the history view notes-1 files goes under `app`.
  - Here: `3b932d0`, this plan.
  
  **Day 0 was not rebuilt.** It is tagged history, so the replay commits the app's name on top of it, the way it commits the license: `app_name` runs after `license` and before any session, applies `0c-app-name` (package, description, README line, `Cargo.lock`) and `0d-sync-app-link`, then moves the backlog's category with `set --cat` in a store-only commit. No tag moved and nothing was force-pushed. The question left both ways open and the director named only the repo; this is the one that rewrites no public ref.
  
  **The category is `app`.** The director's word for the repo, used for the category too. `prime` prints `app 2` and `[app]`.
  
  **Proved.** `story/replay.sh --from ~/Documents/code`, exit 0, twice: on the release the repos pin (0.5.2) and on this repo's HEAD build through `MESHWORK_BIN`. In both outputs the old name appears nowhere, refs read `meshwork-demo-notes-app#nt-…`, the refused close refuses, and all four closes print `verify exit 0` with no uncommitted-tree note.
  
  **Left as they are.** `src/cli.rs`, `tests/notes/cli.rs` and the `cli_` tests in the app: that module parses the command line. The plan's "run from the command line" and the README's usage transcript: both are true of the binary. The `0a` patch's hunk header and the minus lines of `0c` and `0d` quote day 0's text.
  
  **For jbrubin-net.** Its tapes and specimens under `site/tapes/meshwork/` and `site/specimens/meshwork/` name the old repo in ten files, with the old patch names and the `cli` category in their captures. They are that repo's to re-tape, from the story at `bc50353` once it is pushed.
- 2026-12-03T19:07Z [claude (4b228d16-008b-475a-aa6e-c7086f21717e)] Pushed on the director's word in this session, 2026-12-03: `meshwork-demo-notes-app` at `c878936`, `meshwork-demo-notes-sync` at `cb6647f`, `meshwork-demo-notes-portfolio` at `bc50353`. Each was a fast-forward of `main`, and each remote head matches. `scripts/demo-full.sh`, which clones all three from GitHub, then exited 0: the old name is nowhere in its output, refs read `meshwork-demo-notes-app#nt-…`, the refused close refuses and the four closes print `verify exit 0`.
