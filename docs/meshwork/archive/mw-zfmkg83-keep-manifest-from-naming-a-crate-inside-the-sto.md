---
id: mw-zfmkg83
title: Keep `manifest=` from naming a crate inside the store — a store-only merge runs its own build.rs and tests at start with no approval
parent: mw-vzd5c00
category: core/verify
seq: 20
verify: run cargo test e2e::manifest_inside_the_store
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07
status: done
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
- 2026-12-25T16:33Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T16:46Z doing→done — verify exit 0 @ a52aae6+1

## comments
- 2026-12-25T16:46Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built the first of the body's two options: the manifest is held, and provenance still reads every path under `docs/meshwork/` as store. DESIGN §12b says so in the DSL paragraph, beside `manifest=`.
  
  Two layers, because the text is not the only way in:
  
  - The parser refuses the text (`verify_dsl::manifest_ok`): lint reports `verify-malformed`, and `add`, `set --verify`, `start`, `verify` and `close` refuse. The path is read with empty and `.` steps dropped and ASCII case folded, so `./docs//meshwork/…` and `docs/MESHWORK/…` are refused as `docs/meshwork/…` is. Re-run before the fix: all three spellings spawned cargo at `start`.
  - The executor refuses a manifest that resolves into the store by another way (`provenance::in_store`, from `verify_exec::confine_manifest`): `manifest=tools/helper/Cargo.toml` where `tools/helper` is a link to `docs/meshwork/attachments/helper` parsed, and was spawned, before the fix.
  
  `start` on the link case still transitions and its red-check runs nothing without saying so. That silence is mw-gdfn9bf's.
  
  Mutation-tested, each caught: the text check comparing case exactly, and with `.` steps kept (`verify_dsl::manifest_refuses_a_crate_inside_the_store`, `e2e::manifest_inside_the_store_runs_nothing`); the executor's check disabled (`e2e::manifest_inside_the_store_through_a_link_is_refused`).
  
  One mutation survives on this machine: `in_store` comparing canonical paths in place of directory entries. On APFS `realpath` restores the stored case, so a link spelled `../DOCS/MESHWORK/…` canonicalizes to the store's own path and both forms refuse it. The entry comparison is kept for filesystems where `realpath` keeps the spelling it was given (a Linux directory with case folding on), and no test here can show the difference.
