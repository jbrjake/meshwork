// mw-pvfrpd4: mirror is append-only and UNRETRACTABLE, so `mirror push`
// refuses off the repo's default branch — a push from a feature branch
// would publish issues/comments for state that may rebase away or never
// merge. Default branch = local `origin/HEAD` ref, zero network (MW-J6);
// indeterminate is a refusal too. `[mirror] allow_non_default = true` is
// the loud escape hatch. The guard rules BEFORE M3 builds the push path,
// and until then every refusal says first that there is no push to fix.

/// Off the default branch: the guard's refusal names both branches. On
/// it: the stub error alone.
#[test]
fn mirror_branch_guard() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "seed"]);
    git(&repo, &["branch", "-M", "main"]);
    // origin/HEAD is a plain local symbolic ref — no remote, no network.
    git(
        &repo,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );

    git(&repo, &["checkout", "-qb", "feature-x"]);
    let assert = meshwork(&repo).args(["mirror", "push"]).assert().failure();
    let err = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("feature-x") && err.contains("main"),
        "names both branches: {err}"
    );
    assert!(err.contains("mirror push refused"), "the guard still rules: {err}");

    git(&repo, &["checkout", "-q", "main"]);
    let assert = meshwork(&repo).args(["mirror", "push"]).assert().failure();
    let err = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("not built yet"),
        "on default → through to the stub: {err}"
    );
    assert!(!err.contains("mirror push refused"), "nothing held it: {err}");
}

/// A refusal of the guard names a fix, and the fix earns nothing while
/// mirror is unbuilt: the first line says so, ahead of the guard's.
#[test]
fn mirror_push_says_not_built_first() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let assert = meshwork(&repo).args(["mirror", "push"]).assert().failure();
    let err = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    let mut lines = err.lines();
    assert_eq!(
        lines.next(),
        Some("meshwork: mirror is not built yet; everything else works offline"),
        "{err}"
    );
    let rest: String = lines.collect::<Vec<_>>().join("\n");
    assert!(
        rest.contains("nothing to fix until it is") && rest.contains("set-head"),
        "the guard's verdict follows, as what will hold then: {err}"
    );
}

/// No origin/HEAD → indeterminate default → refused with the fix named;
/// the config override lets the push proceed but stays loud in output.
#[test]
fn mirror_branch_guard_indeterminate_and_override() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "seed"]);
    git(&repo, &["checkout", "-qb", "feature-y"]);

    let assert = meshwork(&repo).args(["mirror", "push"]).assert().failure();
    let err = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    assert!(
        err.contains("default branch") && err.contains("set-head"),
        "indeterminate refuses with the fix: {err}"
    );

    // The loud escape hatch (mw-pvfrpd4): guard skipped, override named.
    let cfg = repo.join("docs/meshwork/config.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    std::fs::write(&cfg, format!("{text}\n[mirror]\nallow_non_default = true\n")).unwrap();

    let assert = meshwork(&repo).args(["mirror", "push"]).assert().failure();
    let out = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let err = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    assert!(
        out.contains("allow_non_default") && out.contains("feature-y"),
        "override is loud: {out}"
    );
    assert!(
        err.contains("not built yet"),
        "push path reached (still the stub): {err}"
    );
}
