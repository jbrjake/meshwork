---
id: mw-kkj1k2s
title: Link the v0.6.0 release notes to the case study at docs/archive/CASE-STUDY-sessions-on-0.5.md
status: done
category: meta/docs
verify: "all(contains docs/release-notes/RELEASE-NOTES-v0.6.0.md /blob\\/v0\\.6\\.0\\/docs\\/archive\\/CASE-STUDY-sessions-on-0\\.5\\.md/, lacks docs/release-notes/RELEASE-NOTES-v0.6.0.md /blob\\/v0\\.6\\.0\\/docs\\/CASE-STUDY/)"
docs:
  - docs/release-notes/RELEASE-NOTES-v0.6.0.md#meshwork-v060
seq: 150
created: 2026-12-05T19:55Z
---

The director, 2026-12-05, in the session that filed this: "the 0.6.0 release
notes need the link to the case study corrected".

`docs/release-notes/RELEASE-NOTES-v0.6.0.md` line 5 links the case study as
`https://github.com/jbrjake/meshwork/blob/v0.6.0/docs/CASE-STUDY-sessions-on-0.5.md`.
52a20fb moved that file to `docs/archive/CASE-STUDY-sessions-on-0.5.md`, and
v0.6.0 is not cut: no such tag on this clone or on GitHub, and `Cargo.toml`
is at 0.5.3. A tag cut from here has nothing at the linked path.
`.github/workflows/release.yml` makes the tagged commit's notes the GitHub
Release body, so the release's first link would 404.

The fix is the path inside that one URL:
`blob/v0.6.0/docs/archive/CASE-STUDY-sessions-on-0.5.md`. No other tracked
file carries a `blob/` link to the case study.

The notes are the director's document. The edit is left uncommitted in the
tree for him to review and commit, and it has to be committed before the cut
for the release body to carry it.

## log
- 2026-12-05T19:55Z created
- 2026-12-05T19:55Z open→doing — claimed by claude (339908f7-6dbc-42bf-a122-120b662aa57c)
- 2026-12-05T19:58Z doing→done — verify exit 0 @ 96f8001+20

## comments
- 2026-12-05T19:58Z [claude (339908f7-6dbc-42bf-a122-120b662aa57c)] The one URL on line 5 of docs/release-notes/RELEASE-NOTES-v0.6.0.md now reads blob/v0.6.0/docs/archive/CASE-STUDY-sessions-on-0.5.md. ./verify_meshwork.sh was green over that edit in the working tree (all nine sections, exit 0). The edit is uncommitted at this close: the notes are the director's document and the commit is his. release.yml reads the notes from the tagged commit, so the link reaches the release only if that commit precedes the cut.
