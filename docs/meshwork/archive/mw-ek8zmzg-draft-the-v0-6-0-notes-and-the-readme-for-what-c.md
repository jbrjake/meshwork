---
id: mw-ek8zmzg
title: "Draft the v0.6.0 notes and the README for what changed since the notes were last updated, uncommitted for the director"
status: done
category: meta/release
verify: contains docs/release-notes/RELEASE-NOTES-v0.6.0.md /--unlabel/
docs:
  - docs/release-notes/RELEASE-NOTES-v0.6.0.md#fixes
seq: 107
created: 2026-12-07T18:14Z
---

The director, 2026-12-07: "review the changes since the last the 0.6.0 release notes were updated, and make sure anything super important is added. then, do the same with the readme. draft, don't commit, so i can review first. only stuff a user would actually care about and that impacts them."

The notes were last updated in 8bde729; the 44 commits after it are the range. Both files stay uncommitted for the director. A line that says something was broken is checked against the v0.5.3 binary first: a defect that was introduced and fixed between releases is not a user's news.

## log
- 2026-12-07T18:14Z created
- 2026-12-07T18:15Z open→doing — claimed by claude (565f42df-a68d-40cf-902c-363149079e32)
- 2026-12-07T18:33Z doing→done — verify exit 0 @ b835090+21

## comments
- 2026-12-07T18:33Z [claude (565f42df-a68d-40cf-902c-363149079e32)] What the 44 commits past 8bde729 held, and how each drafted line was checked: every scenario ran through `~/.meshwork/versions/v0.5.3/meshwork` and `target/debug/meshwork` side by side in scratch repos.
  
  In v0.5.3 and fixed at HEAD. The review marks only findings 1 and 5 "In v0.5.3"; these reproduced on the release too: 1 (a dash-led `package=` value: the cargo runner ran at `start` and again at `close`), 2 (`lint --fix` removed a hand copy named `new-task.md`), 3 (`set --body` over an unclosed fence dropped the log and comments), 4 (`close` lost a comment made during a 4s verify), 5 (`q` ran `COPY … TO` and `CREATE TABLE`), 6 (a branching needs cycle: `lint` and `stats` both killed at 10s), 7 (`drop <prefix>` dropped the first task), 8 (`set <id> --parent <id>` taken, `tree` aborted), 9 (`set --verify` over a block value kept the old line), 15 (a union merge put a docs link under `category`, lint silent), 16 (`lint --fix` on a duplicated list key left a parse error), and two handoffs merged into one block. 12 and 13 by reading `hooks/session-start.sh` at the v0.5.3 tag: the move into the cache is unchecked and the cached binary's one test is `-x`.
  
  Did not reproduce on v0.5.3: writes lost by concurrent verbs on one file (in finding 18). 20 comments at once, then 12 `set --docs` with 12 comments at once, each kept every write on both binaries. So the notes and the README state the lock as what HEAD does (a verb behind a 3s holder waited 3.0s; behind a 33s holder it refused at 30.0s and wrote nothing), not as a fix.
  
  Drafted, uncommitted for the director. Notes: a fourth intro bullet; one bullet under the questions section (`close` and `drop` over an open question); `set --label` / `--unlabel` and the store lock under smaller additions; a new section, "security and data loss fixes", ahead of "fixes". README: one sentence in the concurrency paragraph (the lock) and one paragraph in the query section (`q` only reads). `scripts/check-readme-transcripts.sh` exit 0 over the edited README.
  
  Left out as not a user's news: findings 10 and 17 and the `children done` item (they fix features v0.5.3 does not have), 14, 19 to 24, and the rest of 18.
