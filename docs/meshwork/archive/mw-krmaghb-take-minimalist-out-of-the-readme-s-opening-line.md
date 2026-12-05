---
id: mw-krmaghb
title: Take minimalist out of the README's opening line and the plugin's description
status: done
category: meta/docs
verify: "all(lacks README.md /[Mm]inimalis[tm]/, lacks .claude-plugin/plugin.json /[Mm]inimalis[tm]/)"
docs:
  - CLAUDE.md#the-rest-of-the-tree
seq: 150
created: 2026-12-05T19:28Z
---

The director, 2026-12-05, in the session that filed this: "strip
'minimalist' from the project docs...it no longer applies at this point."

The word is in two tracked files and nowhere else in the tree or the store:

- `README.md` line 5, the opening sentence: "An opinionated, minimalist
  todo list for clankers."
- `.claude-plugin/plugin.json`, the `description`: "Opinionated minimalist
  todo list for clankers." The marketplace entry carries no description of
  its own, so this is the text an install shows.

Take the word out of both and change nothing else on either line. The
README is the director's: the edit stays uncommitted for him to review and
commit, with the manifest line beside it.

Outside the tree, the GitHub About line of jbrjake/meshwork says
"opinionated minimalist todo graph for clankers". That is a setting on the
public repo and his to change.

## log
- 2026-12-05T19:28Z created
- 2026-12-05T19:29Z open→doing — claimed by claude (88c597a0-8931-4314-8fb7-4814bd45049a)
- 2026-12-05T19:31Z doing→done — verify exit 0 @ 09985d7+21
