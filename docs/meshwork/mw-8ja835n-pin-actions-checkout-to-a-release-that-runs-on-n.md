---
id: mw-8ja835n
title: "Pin actions/checkout to a release that runs on Node 24, and see warm-cache green on all four targets at HEAD"
status: open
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
