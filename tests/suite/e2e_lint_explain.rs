// e2e part-file: `lint --explain <code>` knows which codes lint has. A
// code it has never heard of is refused before anything is repaired or
// printed; a code it knows, with no finding, still reads as clean.
// Included by e2e.rs.

#[test]
fn lint_explain_refuses_an_unknown_code() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    add_id(&repo, &["add", "A task", "--verify", "exists docs/meshwork/config.toml"]);

    let refused = meshwork(&repo).args(["lint", "--explain", "nosuchcode"]).assert().failure();
    assert!(stdout_of(&refused).is_empty(), "nothing reads as a report");
    let err = stderr_of(&refused);
    assert!(err.contains("lint has no code `nosuchcode`"), "{err}");
    assert!(err.contains("verify-shell") && err.contains("fence-unclosed"), "names the codes: {err}");

    // A near miss names what it is near, not the whole list.
    let err = stderr_of(&meshwork(&repo).args(["lint", "--explain", "verify-shel"]).assert().failure());
    assert!(err.contains("verify-shell") && !err.contains("fence-unclosed"), "{err}");

    // Refused in JSON as well, and ahead of any repair.
    meshwork(&repo).args(["lint", "--explain", "nosuchcode", "--json"]).assert().failure();
    meshwork(&repo).args(["lint", "--fix", "--explain", "nosuchcode"]).assert().failure();

    // A code lint has, with nothing to report under it.
    let out = stdout_of(&meshwork(&repo).args(["lint", "--explain", "fence-unclosed"]).assert().success());
    assert!(out.contains("no fence-unclosed findings"), "{out}");
}
