---
id: mw-1ff5x2a
title: Make `import todo` and adopt.md agree on what happens to the imported TODO.md
parent: mw-n4csnfp
category: skill
seq: 80
verify: "all(lacks .claude/skills/meshwork/references/adopt.md /delete TODO\\.md/, contains .claude/skills/meshwork/references/adopt.md /git mv TODO\\.md/)"
docs:
  - .claude/skills/meshwork/references/adopt.md#adopting-meshwork-in-a-repo-todomd-retirement
status: done
created: 2026-12-06T14:04Z
blocked-reason:
---
`import todo` ends:

    next: review with `meshwork ready` + `lint`, then archive the source (git mv TODO.md docs/archive/) — history never deletes

`references/adopt.md` step 5 says to delete it in the same commit: "delete
TODO.md (its content now lives in `docs/meshwork/`)". An adopter following
the skill reads both in one sitting. The hint is from the first `import`
(2026-08-04); adopt.md's step is two days younger. Neither changed in 0.6.0.

Done, once the director says which holds: one of the two is changed to say
what the other does. The verify assumes the hint changes; `set --verify`
if it is adopt.md.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→blocked — a question for the director: import todo ends by telling the adopter to archive the source (git mv TODO.md docs/archive/); adopt.md step 5 says to delete TODO.md in the same commit. Which is it — delete, or archive?
- 2026-12-06T14:11Z blocked→open — director answered
- 2026-12-06T14:13Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:19Z doing→done — verify exit 0 @ 255438b+19

## comments
- 2026-12-06T14:11Z [claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)] director, asked "import todo ends by telling the adopter to archive the source (git mv TODO.md docs/archive/); adopt.md step 5 says to delete TODO.md in the same commit. Which is it — delete, or archive?": "archive."
