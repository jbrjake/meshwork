// What `start` prints under its transition line — the moment an agent
// commits to a task is the moment a line about that task gets read.

/// A task with `docs:` links says so at `start`: the count, and the call
/// that prints them. A task with none prints the transition and no more.
#[test]
fn start_names_linked_docs() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    std::fs::write(
        repo.join("docs/SPEC.md"),
        "# Spec\n\n## Doors\n\n## Hinges\n",
    )
    .unwrap();

    let two = add_id(
        &repo,
        &[
            "add", "Fix the door check", "--docs", "docs/SPEC.md#doors", "--docs",
            "docs/SPEC.md#hinges", "--verify", "true",
        ],
    );
    let out = stdout_of(&meshwork(&repo).args(["start", &two]).assert().success());
    assert_eq!(
        out,
        format!("{two} open→doing\ndocs: 2 linked — show {two} --docs prints them\n")
    );

    let one = add_id(
        &repo,
        &["add", "Oil the hinge", "--docs", "docs/SPEC.md#hinges", "--verify", "true"],
    );
    let out = stdout_of(&meshwork(&repo).args(["start", &one]).assert().success());
    assert_eq!(
        out,
        format!("{one} open→doing\ndocs: 1 linked — show {one} --docs prints it\n")
    );

    let none = add_task(&repo, "No links");
    let out = stdout_of(&meshwork(&repo).args(["start", &none]).assert().success());
    assert_eq!(out, format!("{none} open→doing\n"));

    // `--json` carries the count, zero included; the other transitions
    // carry no such key.
    let linked = add_id(
        &repo,
        &["add", "Hang the door", "--docs", "docs/SPEC.md#doors", "--verify", "true"],
    );
    let out = stdout_of(
        &meshwork(&repo)
            .args(["start", &linked, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["data"]["docs"], 1, "{out}");
    let out = stdout_of(
        &meshwork(&repo)
            .args(["block", &linked, "--reason", "waiting on the frame", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["data"].get("docs").is_none(), "{out}");
}
