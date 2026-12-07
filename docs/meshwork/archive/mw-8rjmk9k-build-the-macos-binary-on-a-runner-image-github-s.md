---
id: mw-8rjmk9k
title: Build the macOS binary on a runner image GitHub still offers — macos-14 is retired and its job is refused
status: done
category: meta/ci
discovered-from: mw-zykh772
verify: "all(lacks .github/workflows/release.yml macos-14, lacks .github/workflows/warm-cache.yml macos-14, contains .github/workflows/release.yml macos-26, contains .github/workflows/warm-cache.yml macos-26)"
docs:
  - CLAUDE.md#the-rest-of-the-tree
seq: 5
created: 2026-12-07T19:37Z
---

The first build of main on GitHub since v0.5.3 (warm-cache run 47900840113, 2026-12-07) cancelled its macOS job with: The configuration 'macos-14-arm64-us-default' is not supported. actions/runner-images' README lists two macOS arm64 images, macos-26 (macos-latest) and macos-15. release.yml names macos-14 too, so the v0.6.0 tag would have published a release with no macOS binary. Both workflows move to macos-26, the newer of the two and so the last to be retired.

## log
- 2026-12-07T19:37Z created
- 2026-12-07T19:37Z open→doing — claimed by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T19:37Z doing→done — verify exit 0 @ 834153a+22
