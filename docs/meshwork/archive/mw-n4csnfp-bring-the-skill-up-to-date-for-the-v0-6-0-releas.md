---
id: mw-n4csnfp
title: Bring the skill up to date for the v0.6.0 release — every claim it makes checked against the binary at HEAD
status: done
category: skill
verify: children done
docs:
  - CLAUDE.md#hard-boundaries
seq: 90
created: 2026-12-06T13:53Z
---

The director, 2026-12-06, in the session that filed this: "make sure our
claude skill is fully up to date for the upcoming 0.6.0 release".

The skill is `.claude/skills/meshwork/`: SKILL.md (its frontmatter's
description and `allowed-tools` grant, and its body) and the ten files under
`references/`. It is what the v0.6.0 tag publishes to every adopter.

The arch tests already hold that every verb, sub-verb and `add`/`set` flag
is named and granted. What nothing holds is whether each sentence is still
true of the binary at HEAD, 130 commits past v0.5.3. So the work is a read
of every claim against the binary: each `--help`, each example run in a
scratch store, each thing `docs/release-notes/RELEASE-NOTES-v0.6.0.md` says
the release does and the skill should teach.

Each finding is a child of this task with a verify of its own. A claim that
checks out needs nothing.

## log
- 2026-12-06T13:53Z created
- 2026-12-06T13:53Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:25Z doing→open
- 2026-12-06T14:42Z open→done — verify exit 0 @ 5049fc1+22

## comments
- 2026-12-06T14:12Z [claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)] What was checked, what held, what changed, what is held for the director.
  
  Checked. Every `--help` screen, top level and each sub-verb, against the verbs and flags the skill names. Then the skill's claims run against the binary built from HEAD, in two scratch stores registered in a scratch portfolio: every example in `references/authoring.md`, `verifies.md`, `asks.md`, `queries.md`, `lint.md` and `spec.md` as written; `start`'s refusal and red-check; `block --director`, `reopen --answer` and the plain `reopen` that is refused; `drop` with and without a reason; what `close`, `add --from`, `dep add` onto an ask and `start` print; `lint <id>`, `lint --session`, `lint --fix <id>` on real duplicate-key damage, `lint --explain`; an ask filed, answered, adopted; an inbound ask aged past 14 days; `show <repo>#<id>`; each `portfolio` verb; the `upstream` view and its `prime` line; ready ages. `references/install.md` and `migrate.md` were read against `hooks/session-start.sh` and `.github/workflows/release.yml`. Each item under "the agent skill" in the v0.6.0 notes was found in the skill.
  
  Held. Everything in that list reads as the binary behaves, the quoted output lines byte for byte, apart from what follows.
  
  Changed, one child each:
  
  - `portfolio spec list` was named nowhere. `arch::skill_names_every_verb_and_flag` looked for the last two words of a three-deep verb; it now looks for the whole path, was watched red on that one verb, and is green.
  - The description's triggers said `meshwork/` and `"meshwork — N open"`. The store is `docs/meshwork/`, and the digest opens with the repo's name. Angle brackets in a description reach the session as `&lt;` and `&gt;`, so the new text has none.
  - `add --from` also asks about a task this session closed (`authoring.md`).
  - The held question's place in `blocked` and in SQL (`queries.md`); the triage age's config key (`lint.md`).
  - The Windows asset in `install.md`: what the workflow builds and the hook does not fetch. Nothing ran on Windows.
  - `children done` in the two grammar lists for recasting shell verifies (`migrate.md`, `adopt.md`).
  - `init`'s help line said `meshwork/ store`; it says `docs/meshwork/`. This one is the binary, not the skill.
  
  Not changed, on purpose: `mirror` is not in the skill. Its help line says `not built yet`, and the arch test leaves such a verb out.
  
  Held for the director, as questions on two children: what a session does with a `doing` task another session claimed, where `prime` and the skill disagree; and whether an imported TODO.md is deleted (`adopt.md`) or archived (`import todo`'s closing line).
