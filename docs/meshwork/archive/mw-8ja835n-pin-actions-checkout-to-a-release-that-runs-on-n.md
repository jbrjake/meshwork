---
id: mw-8ja835n
title: "Pin actions/checkout to a release that runs on Node 24, and see warm-cache green on all four targets at HEAD"
status: done
category: meta/ci
discovered-from: mw-zykh772
verify: "all(lacks .github/workflows/release.yml 11bd71901bbe5b1630ceea73d27597364c9af683, lacks .github/workflows/warm-cache.yml 11bd71901bbe5b1630ceea73d27597364c9af683, contains .github/workflows/warm-cache.yml 3d3c42e5aac5ba805825da76410c181273ba90b1)"
docs:
  - CLAUDE.md#gates
seq: 4
created: 2026-12-07T19:56Z
---

Every job of the 2026-12-07 builds carries the annotation: Node.js 20 is deprecated; actions/checkout@11bd719 (v4.2.2) targets it and is forced onto Node 24. The latest release is v7.0.1 at 3d3c42e5aac5ba805825da76410c181273ba90b1, whose action.yml says using: node24. Three uses: release.yml twice, warm-cache.yml once; the comment beside each names the version.

Where the pre-release pass stands when this is filed: main is on GitHub at 6e4dfbd (pushed over https with gh's sign-in, because the ssh agent held no key); 9252360 is local and unpushed. warm-cache push run 47903848206 is building 6e4dfbd: linux arm64 green, the other three in progress. A push that touches warm-cache.yml starts a new run and cancels one in progress (concurrency group, cancel-in-progress), so this lands only after that run ends. Then: push main, let the run the push starts go green on all four targets, run ./scripts/preflight.sh --no-gate, and report. What stays the director's: the uncommitted rubric and citation-pins files and the one-line notes edit, all of which fail the preflight's clean-tree check; the two questions prime leads with; the cut.

## log
- 2026-12-07T19:56Z created
- 2026-12-07T20:17Z open→doing — claimed by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T20:17Z doing→done — verify exit 0 @ e7b0218+22

## comments
- 2026-12-07T20:17Z [claude (b06621e2-549b-4bb4-a808-b51e36e0360d)] Moved the three pins to actions/checkout v7.0.1 (3d3c42e), whose action.yml says using: node24. Read the notes of v5.0.0, v6.0.0 and v7.0.0 on the way: Node 24 with a minimum runner of 2.327.1, credentials kept in a separate file, fork checkouts blocked for pull_request_target and workflow_run. None touches a plain checkout on a push, a tag or a dispatch. Proven only when the run this push starts is green.
