---
id: mw-zfmkg83
title: Keep `manifest=` from naming a crate inside the store — a store-only merge runs its own build.rs and tests at start with no approval
parent: mw-vzd5c00
category: core/verify
seq: 20
verify: run cargo test e2e::manifest_inside_the_store
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: open
created: 2026-12-25T15:20Z
---
`manifest=` takes any repo-relative `Cargo.toml` (`manifest_ok`,
src/verify_dsl.rs:456; `confine_manifest`, src/verify_exec.rs:213, confines it to
the repo, not out of the store), and the ride-along guard reads every path under
`docs/meshwork/` as store (`STORE_PREFIX`, src/provenance.rs:20). So a branch
whose every path is under `docs/meshwork/` — a task with `verify: run cargo test
manifest=docs/meshwork/attachments/helper/Cargo.toml looks_fine` and the crate
beside it (`Cargo.toml`, `build.rs`, `src/lib.rs`) — has store-only provenance,
and its code runs with no approval.

Merged `--no-ff` into a clone with no `MESHWORK_TRUST`: `lint` has no finding;
`start` red-checks, and both `build.rs` and the test body ran; `verify` and
`close` pass (`doing→done (verify exit 0)`). Control: the same branch with the
crate at `tools/helper/` is gated — `red-check skipped … run verify gated`,
`refusing run verify`, and nothing ran. v0.6.0 has no `manifest=`, so a `run`
there builds only the root workspace.

**Done when** a store-only arrival cannot name code it carried. Either the
grammar and the executor refuse a `manifest=` under `docs/meshwork/`, or
provenance stops reading a path the verify's manifest reaches as store; the
first is the smaller change, and DESIGN §12b says which was taken.
`e2e::manifest_inside_the_store_*` replays the branch above and shows nothing
spawned at `start`, `verify` and `close`; `references/verifies.md` says the same
of `manifest=`.

## log
- 2026-12-25T15:20Z created
