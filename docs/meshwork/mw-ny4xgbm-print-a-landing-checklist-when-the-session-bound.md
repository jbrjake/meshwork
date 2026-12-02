---
id: mw-ny4xgbm
title: "Print a landing checklist when the session-boundary hook fires — store files uncommitted, tasks this session holds in doing, whether the next ready task has a handoff"
category: plugin/hook
seq: 170
needs: [mw-7t3twtn]
verify: run cargo test e2e::plugin_hook_landing_checklist
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook
status: open
created: 2026-12-02T15:39Z
parent: mw-pgdgnfm
---
Ruled in. The owner, 2026-12-02, in session: "19 and 20 also seem like good ideas." This is the
case study's item 20.

When the session-boundary hook fires (past the context line, after a `close` or before a `start`),
it appends three lines to its message:

- store files under `docs/meshwork/` that are modified or untracked (git status, read-only);
- tasks this session still holds in `doing` (the shim's session author; `claimed-by:`);
- whether the next ready task carries a `handoff:`.

Each line prints only when it has something to say. The case study cites a repeated-wrap-up
session that ended with uncommitted store changes and a handoff rewritten three times
(`[d7998371]`).

## log
- 2026-12-02T15:39Z created
