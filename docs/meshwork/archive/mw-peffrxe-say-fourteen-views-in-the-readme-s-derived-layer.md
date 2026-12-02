---
id: mw-peffrxe
title: "Say fourteen views in the README's derived-layer sentence, which the upstream view left one short"
status: done
category: meta/readme
discovered-from: mw-pepfjnw
verify: lacks README.md /thirteen views/
docs:
  - README.md#but-you-can-query-it-like-a-database
seq: 390
created: 2026-11-18T17:13Z
blocked-reason:
---

README.md:451 reads "a derived layer of thirteen views". The `upstream` view makes it fourteen: FORMAT.md §Views, DESIGN, `q --help` and the conformance corpus say fourteen as of the change that added it.

The README is the owner's, and this sentence is his prose, so nothing is drafted in the tree: the word is put to him as a question and changed on his answer, by him or on his word. Whether the paragraph should also name the new view is his call too; it names `spans`, `facts` and `graph` today.

## log
- 2026-11-18T17:13Z created
- 2026-11-18T17:13Z open→blocked — a question for the owner: README.md:451 says the derived layer is 'thirteen views'; the upstream view makes it fourteen. Nothing is drafted. Change the word to fourteen on your say, or is the sentence yours to rewrite?
- 2026-12-02T15:17Z blocked→open — owner answered
- 2026-12-02T15:19Z open→done — verify exit 0 @ 9583edf+3

## comments
- 2026-12-02T15:17Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] owner, asked "README.md:451 says the derived layer is 'thirteen views'; the upstream view makes it fourteen. Nothing is drafted. Change the word to fourteen on your say, or is the sentence yours to rewrite?": "ok i'm good with the readme change, and i updated thirteen to fourteen. commit."
- 2026-12-02T15:19Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] The owner changed the word himself and said so in this session, 2026-12-02: "i updated thirteen to fourteen". His edit read "fourteeen"; one letter was taken out before the commit and he was told in the same turn. Committed at 9583edf with the closing-tasks change; the gate is green on that commit.
