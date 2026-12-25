//! E2E scenario tests — the real binary against real git in tempdirs
//! (DESIGN §13). Zero network anywhere (MW-J6).
//!
//! Tests live in `include!`d part-files so test paths stay flat
//! (`e2e::<name>` — TRACE.md and gate §6 grep full paths) while each file
//! respects the 500/750 line caps.

use crate::common::{copy_dir, fixtures_root, git};
use assert_cmd::Command;
use std::path::Path;

/// Fresh tempdir with an initialized git repo inside, isolated from the
/// machine's git config.
fn git_repo(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join(name);
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "user.name", "Fixture User"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    (dir, repo)
}

/// Copy a fixture repo into a tempdir and git-init it — the binary demands
/// a git toplevel, and the committed corpus is never touched (DESIGN §13).
fn fixture_repo(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join(name);
    copy_dir(&fixtures_root().join(name), &repo);
    git(&repo, &["init", "-q"]);
    (dir, repo)
}

fn meshwork(dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("meshwork").unwrap();
    cmd.current_dir(dir);
    // The suite's checkout is the reviewed one by definition — grant the
    // MW-E5 env trust so every non-trust test runs ungated. The trust
    // tests themselves strip this (e2e_verify_trust.rs `untrusted`).
    cmd.env("MESHWORK_TRUST", "1");
    // Hermetic by construction (mw-k7r5): single-repo verbs discover the
    // registry via HOME's default path, so a real portfolio checkout on
    // the machine must never reach a test. Tests wanting registry context
    // set MESHWORK_PORTFOLIO (or HOME) explicitly — later env() wins.
    cmd.env("HOME", dir);
    cmd.env_remove("MESHWORK_PORTFOLIO");
    // No session author unless a test names one: `add` and `close` print
    // and record more when one is set.
    cmd.env_remove("MESHWORK_AUTHOR");
    // Every `run` takes the route the test's clone gives it: a developer's
    // exported MESHWORK_RUNNER would hold each one to a runner of theirs.
    cmd.env_remove("MESHWORK_RUNNER");
    cmd
}

fn init_store(repo: &Path) {
    meshwork(repo).arg("init").assert().success();
}

fn stdout_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8(assert.get_output().stdout.clone()).unwrap()
}

fn stderr_of(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8(assert.get_output().stderr.clone()).unwrap()
}

fn task_file(repo: &Path, id: &str) -> std::path::PathBuf {
    // Root first, then archive/ — terminal tasks move there (mw-45e2qf4).
    ["docs/meshwork", "docs/meshwork/archive"]
        .iter()
        .filter_map(|dir| std::fs::read_dir(repo.join(dir)).ok())
        .flatten()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&format!("{id}-"))
        })
        .unwrap_or_else(|| panic!("no file for {id}"))
}

fn add_task(repo: &Path, title: &str) -> String {
    add_id(repo, &["add", title, "--verify", "true"])
}

fn add_id(repo: &Path, args: &[&str]) -> String {
    let out = meshwork(repo).args(args).assert().success();
    stdout_of(&out).lines().next().unwrap().to_string()
}

include!("e2e_add_batch.rs");
include!("e2e_addressed.rs");
include!("e2e_archive.rs");
include!("e2e_batch_keys.rs");
include!("e2e_asks.rs");
include!("e2e_asks_groups.rs");
include!("e2e_children_done.rs");
include!("e2e_claim.rs");
include!("e2e_close_leaves.rs");
include!("e2e_comment_identity.rs");
include!("e2e_commit_trace.rs");
include!("e2e_concurrent.rs");
include!("e2e_cover.rs");
include!("e2e_crossrepo.rs");
include!("e2e_cycles.rs");
include!("e2e_demo.rs");
include!("e2e_drop.rs");
include!("e2e_forgiveness.rs");
include!("e2e_help.rs");
include!("e2e_q_help.rs");
include!("e2e_value_safety.rs");
include!("e2e_format_marker.rs");
include!("e2e_graph.rs");
include!("e2e_handoff_blocks.rs");
include!("e2e_id_resolution.rs");
include!("e2e_import.rs");
include!("e2e_json_envelope.rs");
include!("e2e_lifecycle.rs");
include!("e2e_lint.rs");
include!("e2e_lint_explain.rs");
include!("e2e_lint_scope.rs");
include!("e2e_ready_since.rs");
include!("e2e_log_table.rs");
include!("e2e_manifest_store.rs");
include!("e2e_merge.rs");
include!("e2e_merged_cache.rs");
include!("e2e_mint_controls.rs");
include!("e2e_minute_stamps.rs");
include!("e2e_mirror_guard.rs");
include!("e2e_needs_verify.rs");
include!("e2e_notes.rs");
include!("e2e_director_question.rs");
include!("e2e_path_confinement.rs");
include!("e2e_plugin_hook.rs");
include!("e2e_plugin_upgrade.rs");
include!("e2e_portfolio.rs");
include!("e2e_prime.rs");
include!("e2e_prime_doing.rs");
include!("e2e_prime_provenance.rs");
include!("e2e_pulse.rs");
include!("e2e_query.rs");
include!("e2e_query_names.rs");
include!("e2e_ready_scope.rs");
include!("e2e_registry.rs");
include!("e2e_render_sanitized.rs");
include!("e2e_runner.rs");
include!("e2e_runner_clock.rs");
include!("e2e_runner_start.rs");
include!("e2e_search.rs");
include!("e2e_session_tally.rs");
include!("e2e_set.rs");
include!("e2e_set_docs.rs");
include!("e2e_set_fields.rs");
include!("e2e_set_labels.rs");
include!("e2e_waive.rs");
include!("e2e_show_docs.rs");
include!("e2e_show_sibling.rs");
include!("e2e_sigpipe.rs");
include!("e2e_spec.rs");
include!("e2e_start_lines.rs");
include!("e2e_strand.rs");
include!("e2e_typed_forms.rs");
include!("e2e_stats.rs");
include!("e2e_verify_migration.rs");
include!("e2e_verify_trust.rs");
include!("e2e_upstream.rs");
include!("e2e_verify_verb.rs");
include!("e2e_verify_grammar.rs");
