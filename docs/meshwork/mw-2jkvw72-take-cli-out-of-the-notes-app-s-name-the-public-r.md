---
id: mw-2jkvw72
title: "Take cli out of the notes app's name — the public repo meshwork-demo-notes-cli, its crate description and README, its task category, the story's patch names"
status: blocked
category: meta/demo
discovered-from: mw-8k2ebh8
verify: lacks docs/PLAN-demo-notes.md meshwork-demo-notes-cli
docs:
  - docs/PLAN-demo-notes.md#repo-meshwork-demo-notes-cli
seq: 185
created: 2026-12-02T22:36Z
blocked-reason: a question for the director
director-question: "The notes app's public repo is meshwork-demo-notes-cli, a name you picked on 2026-10-02. The story now says app wherever it speaks. Rename the repo, and to what? With it go the crate's description, its README, the cli task category and the patch names; day 0 is tagged history, so those change by follow-up commits or a rebuilt day 0."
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
