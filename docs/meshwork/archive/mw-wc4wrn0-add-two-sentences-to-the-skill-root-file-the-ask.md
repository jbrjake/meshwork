---
id: mw-wc4wrn0
title: "Add two sentences to the skill root — file the ask before any workaround, and a question the director declines stays blocked"
parent: mw-x1fsgma
category: docs/skill
seq: 30
verify: "all(contains .claude/skills/meshwork/SKILL.md /before any workaround/, contains .claude/skills/meshwork/SKILL.md /declines stays blocked/)"
docs: [.claude/skills/meshwork/SKILL.md, docs/pending/CASE-STUDY-sessions-on-0.6.md#87-sentences-for-the-skill]
status: done
created: 2026-12-25T01:32Z
---

Two sentences on the page every session loads:

1. Beside the **Asks** line: when another repo's tool, rule or gate stops you,
   file the `to:` ask before any workaround. Three of the angriest incidents on
   0.6 are a session working around a sibling repo and filing nothing (case
   study §4.1).
2. Beside the rule on questions for the director: a question the director
   declines stays blocked; record their words with `comment`, never with
   `reopen --answer`. Today `reopen <id> --answer "not now"` releases the task
   to `open` and `ready` offers it as work (case study §3.2, §9).

The root's body is 8,176 bytes and `scripts/smoke.sh` holds it to 8,192, so the
two sentences are paid for by tightening the page, not by a larger budget. The
wording may be shortened to fit as long as the verify's two phrases stay.

This does not stop a declined question from leading later sessions; that is the
case study's item 1 (`reopen --defer`), which is not ruled.

## log
- 2026-12-25T01:32Z created
- 2026-12-25T02:05Z open→doing — claimed by claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)
- 2026-12-25T02:11Z doing→done — verify exit 0 @ 5e36dca+7

## comments
- 2026-12-25T02:11Z [claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)] Both sentences are on the root. The rule on questions for the director ends "One the director declines stays blocked: `comment` their words, never `--answer`." The Asks line says "Stopped by another repo's tool, rule or gate: file the ask before any workaround."
  
  The root's body is 8,192 of 8,192 bytes. What paid for the two sentences: "Closed tasks archive and stay queryable" (the File line says `search` reads archives), "The store is the worklist" in Start, the pointer to `references/checklist.md` inside Work (its map row stays), "no network" in Boundaries (the opening says it), "and on no closed one" in Done (End says it), and ragged lines reflowed. The next sentence added to the root is paid for the same way.
