//! meshwork — task graph as markdown-in-git, queried with SQL, no database.
//!
//! Library crate: the binary in `main.rs` is a thin CLI shell; everything
//! testable lives here. Normative references: docs/REQUIREMENTS-meshwork.md
//! (`MW-*`) and docs/DESIGN-meshwork.md (`§*`).

pub mod addressed;
pub mod archive;
pub mod cache;
pub mod cli;
pub mod clock;
pub mod cycle;
pub mod docs;
pub mod dup_keys;
pub mod edit;
pub mod facts;
pub mod grammar;
pub mod graph;
pub mod id;
pub mod lint;
pub mod lint_codes;
pub mod lint_covers;
pub mod lint_dupes;
pub mod lint_prose;
pub mod lint_shim;
pub mod lint_tail;
pub mod lint_verify;
pub mod lint_views;
pub mod parse;
pub mod paths;
pub mod provenance;
pub mod pulse;
pub mod reached_for;
pub mod ready_since;
pub mod registry;
pub mod registry_hygiene;
pub mod runner;
pub mod spec;
pub mod store;
pub mod store_lock;
pub mod strand;
pub mod supervise;
pub mod tables;
pub mod trust;
pub mod unwired;
pub mod upstream;
pub mod verify_dsl;
pub mod verify_exec;
pub mod verify_on;
pub mod verify_route;
pub mod views;
pub mod write;
