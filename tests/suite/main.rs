//! meshwork test suite — single integration binary so test paths match
//! TRACE.md names (`fixtures::corpus_covers_features`, `e2e::init_layout`, …).
//! Tiers per DESIGN §13: fixtures = corpus honesty, e2e = real binary in a
//! tempdir. Unit tests live in src/ modules. Everything offline (MW-J6).

mod arch;
mod arch_skill;
mod cache;
mod common;
mod conformance;
mod e2e;
mod fixtures;
mod format;
mod graph;
mod id;
mod lint;
mod parse;
mod perf;
mod perf_wall;
mod query;
mod ride_along;
mod runner;
mod strand_union;
mod stub_curl;
mod stub_gh;
mod synth;
mod tables;
mod unit;
mod verify_dsl;
