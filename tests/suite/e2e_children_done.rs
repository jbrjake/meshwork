// e2e part-file: `children done` — the verify arm an umbrella closes on:
// no task naming it as parent is live. In-process, so no shell and no
// approval gate; refused for a task nothing names. Included by e2e.rs.

/// `meshwork <args>` with no trust granted: what the arm must run under.
fn ungated(repo: &Path, args: &[&str]) -> Command {
    let mut cmd = meshwork(repo);
    cmd.env_remove("MESHWORK_TRUST").args(args);
    cmd
}

/// A child of `parent` whose own verify is a native predicate.
fn child_of(repo: &Path, parent: &str, title: &str) -> String {
    add_id(
        repo,
        &[
            "add",
            title,
            "--verify",
            "exists docs/meshwork/config.toml",
            "--parent",
            parent,
        ],
    )
}

/// The arm passes when no child is live, with no approval asked; a task
/// that never had a child is refused, not passed; and a refused close —
/// or `verify` — prints the live children: id, status, title.
#[test]
fn verify_children_done_arm() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let umbrella = add_id(&repo, &["add", "Umbrella", "--verify", "children done"]);

    // Nothing names it as parent: the arm cannot be green before the
    // work exists.
    let err = stderr_of(&ungated(&repo, &["close", &umbrella]).assert().failure());
    assert!(
        err.contains(&format!("children done: {umbrella} has no children")),
        "{err}"
    );
    assert!(!err.contains("--approve"), "no approval gate: {err}");

    let first = child_of(&repo, &umbrella, "First child");
    let second = child_of(&repo, &umbrella, "Second child");
    let third = child_of(&repo, &umbrella, "Third child");
    ungated(&repo, &["close", &first]).assert().success();
    ungated(&repo, &["start", &second]).assert().success();

    let refused = ungated(&repo, &["close", &umbrella]).assert().failure();
    let err = stderr_of(&refused);
    let lines: Vec<&str> = err.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == format!("live children of {umbrella} (2 of 3):"))
        .unwrap_or_else(|| panic!("the live children are listed:\n{err}"));
    let mut rows = vec![lines[at + 1], lines[at + 2]];
    rows.sort_unstable();
    let mut want = vec![
        format!("  {second}  doing  Second child"),
        format!("  {third}  open  Third child"),
    ];
    want.sort_unstable();
    assert_eq!(rows, want, "{err}");
    assert_eq!(
        lines[at + 3],
        format!(
            "meshwork: {umbrella} stays open: verify failed \u{2014} children done: 2 of 3 \
             children live"
        ),
        "{err}"
    );
    assert!(!err.contains(&first), "a closed child is not listed:\n{err}");

    // `verify` says the same and records nothing.
    let before = std::fs::read_to_string(task_file(&repo, &umbrella)).unwrap();
    let err = stderr_of(&ungated(&repo, &["verify", &umbrella]).assert().failure());
    assert!(err.contains(&format!("live children of {umbrella} (2 of 3):")), "{err}");
    assert!(err.contains("children done: 2 of 3 children live"), "{err}");
    let after = std::fs::read_to_string(task_file(&repo, &umbrella)).unwrap();
    assert_eq!(before, after, "a dry run writes no attempt line");

    // A dropped child is not live; with the last one closed the umbrella
    // closes, ungated.
    ungated(&repo, &["drop", &third]).assert().success();
    ungated(&repo, &["close", &second]).assert().success();
    let out = stdout_of(&ungated(&repo, &["close", &umbrella]).assert().success());
    assert!(
        out.contains(&format!("{umbrella} open\u{2192}done (verify exit 0)")),
        "{out}"
    );
}

/// A live task file that does not parse has no `parent:` to read, so the
/// arm cannot say no child is live: it refuses, naming the file, and
/// passes again once the file parses.
#[test]
fn children_done_refuses_an_unreadable_child() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let umbrella = add_id(&repo, &["add", "Umbrella", "--verify", "children done"]);
    let closed = child_of(&repo, &umbrella, "Closed child");
    let broken = child_of(&repo, &umbrella, "Broken child");
    ungated(&repo, &["close", &closed]).assert().success();

    let path = task_file(&repo, &broken);
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let good = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, good.replacen("status: open", "status: [open", 1)).unwrap();

    for verb in ["verify", "close"] {
        let err = stderr_of(&ungated(&repo, &[verb, &umbrella]).assert().failure());
        assert!(
            err.contains(&format!(
                "children done: {name} does not parse, so its parent cannot be read"
            )),
            "{verb}: {err}"
        );
        assert!(!err.contains("--approve"), "{verb}: no approval gate: {err}");
    }

    std::fs::write(&path, good).unwrap();
    ungated(&repo, &["close", &broken]).assert().success();
    ungated(&repo, &["close", &umbrella]).assert().success();
}

/// The arm is a predicate like any other: it sits inside `all(…)`, lint
/// reads it as grammar and never as shell, anything but its two words is
/// refused where it is written, and the help names it.
#[test]
fn verify_children_done_arm_is_grammar() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let both = add_id(
        &repo,
        &[
            "add",
            "Umbrella with a deliverable",
            "--verify",
            "all(children done, exists docs/NOTES.md)",
        ],
    );
    let child = child_of(&repo, &both, "Only child");

    let lint = stdout_of(&ungated(&repo, &["lint", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&lint).unwrap();
    let on_both: Vec<&str> = v["data"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["subject"] == both.as_str())
        .map(|f| f["code"].as_str().unwrap())
        .collect();
    assert!(
        !on_both.iter().any(|c| c.starts_with("verify-")),
        "grammar, not shell, and nothing wrong with it: {on_both:?}"
    );

    // Each arm of the conjunction holds the close on its own.
    let err = stderr_of(&ungated(&repo, &["close", &both]).assert().failure());
    assert!(err.contains("children done: 1 of 1 children live"), "{err}");
    ungated(&repo, &["close", &child]).assert().success();
    let err = stderr_of(&ungated(&repo, &["close", &both]).assert().failure());
    assert!(err.contains("exists docs/NOTES.md: no such path"), "{err}");
    assert!(!err.contains("live children"), "nothing live to list: {err}");
    std::fs::create_dir_all(repo.join("docs")).unwrap();
    std::fs::write(repo.join("docs/NOTES.md"), "written\n").unwrap();
    ungated(&repo, &["close", &both]).assert().success();

    // A parent whose verify never asks about its children gets no list.
    let plain = add_id(&repo, &["add", "Parent on a file", "--verify", "exists docs/NOPE.md"]);
    child_of(&repo, &plain, "Live child of a plain parent");
    let err = stderr_of(&ungated(&repo, &["close", &plain]).assert().failure());
    assert!(err.contains("exists docs/NOPE.md: no such path"), "{err}");
    assert!(!err.contains("live children"), "{err}");

    // Keyword-led text that is not the arm is refused at authoring.
    for bad in ["children finished", "children", "children done soon"] {
        let err = stderr_of(
            &meshwork(&repo)
                .args(["add", "Malformed", "--verify", bad])
                .assert()
                .failure(),
        );
        assert!(err.contains("children done"), "{bad}: the refusal names the arm: {err}");
    }
    for verb in ["verify", "close"] {
        let help = stdout_of(&meshwork(&repo).args([verb, "--help"]).assert().success());
        assert!(help.contains("children done"), "{verb} --help:\n{help}");
    }
}
