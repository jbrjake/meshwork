// e2e part-file: cycles — the verbs refuse the edge that closes one, and
// the read verbs end on one that reached the store another way.
// Included by e2e.rs.

/// A read verb on a store that holds a cycle: it ends by itself, well
/// inside this bound.
const CYCLE_BOUND: std::time::Duration = std::time::Duration::from_mins(1);

/// Write `needs: [...]` into a task file by hand, as a merge would.
fn hand_write_needs(repo: &Path, id: &str, needs: &[&str]) {
    let path = task_file(repo, id);
    let text = std::fs::read_to_string(&path).unwrap();
    let line = format!("needs: [{}]\nstatus: open\n", needs.join(", "));
    assert!(text.contains("status: open\n"), "{text}");
    std::fs::write(&path, text.replacen("status: open\n", &line, 1)).unwrap();
}

#[test]
fn needs_cycle_is_refused_and_lint_ends() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let a = add_task(&repo, "A first");
    let b = add_task(&repo, "B second");
    let c = add_task(&repo, "C third");

    // dep add: the edge that closes a two-task loop, then a three-task one.
    meshwork(&repo).args(["dep", "add", &a, &b]).assert().success();
    let before = std::fs::read_to_string(task_file(&repo, &b)).unwrap();
    let err = stderr_of(&meshwork(&repo).args(["dep", "add", &b, &a]).assert().failure());
    assert!(
        err.contains(&format!("cycle: {b} → {a} → {b}")),
        "the refusal names the loop: {err}"
    );
    assert_eq!(
        std::fs::read_to_string(task_file(&repo, &b)).unwrap(),
        before,
        "a refused edge writes nothing"
    );
    meshwork(&repo).args(["dep", "add", &b, &c]).assert().success();
    let err = stderr_of(&meshwork(&repo).args(["dep", "add", &c, &a]).assert().failure());
    assert!(err.contains(&format!("cycle: {c} → {a} → {b} → {c}")), "{err}");
    // A diamond is no cycle: a second path to the same task is taken.
    meshwork(&repo).args(["dep", "add", &a, &c]).assert().success();

    // add --batch: a task that needs itself, one that is its own parent,
    // and a loop inside one document. Nothing is written by any of them.
    let files = || std::fs::read_dir(repo.join("docs/meshwork")).unwrap().count();
    let held = files();
    for (batch, says) in [
        (
            "---\nhandle: x\ntitle: Needs itself\nverify: \"true\"\nneeds: [@x]\n---\n",
            "cannot need itself",
        ),
        (
            "---\nhandle: x\ntitle: Its own parent\nverify: \"true\"\nparent: @x\n---\n",
            "cannot be its own parent",
        ),
        (
            "---\nhandle: x\ntitle: X\nverify: \"true\"\nneeds: [@y]\n---\n\
             ---\nhandle: y\ntitle: Y\nverify: \"true\"\nneeds: [@z]\n---\n\
             ---\nhandle: z\ntitle: Z\nverify: \"true\"\nneeds: [@x]\n---\n",
            "needs cycle: ",
        ),
        (
            "---\nhandle: x\ntitle: X\nverify: \"true\"\nparent: @y\n---\n\
             ---\nhandle: y\ntitle: Y\nverify: \"true\"\nparent: @x\n---\n",
            "parent cycle: ",
        ),
    ] {
        let err = stderr_of(
            &meshwork(&repo)
                .args(["add", "--batch", "-"])
                .write_stdin(batch)
                .assert()
                .failure(),
        );
        assert!(err.contains(says), "{says}: {err}");
        assert!(err.contains("nothing written"), "{err}");
        assert_eq!(files(), held, "a refused batch writes no file: {err}");
    }

    // A branching cycle that no verb wrote: hub↔left and hub↔right, as two merged
    // branches leave it. lint reports it and ends; stats ends.
    let (_g2, merged) = git_repo("merged");
    init_store(&merged);
    let hub = add_task(&merged, "Hub");
    let left = add_task(&merged, "Left");
    let right = add_task(&merged, "Right");
    hand_write_needs(&merged, &hub, &[&left, &right]);
    hand_write_needs(&merged, &left, &[&hub]);
    hand_write_needs(&merged, &right, &[&hub]);

    let lint = meshwork(&merged).arg("lint").timeout(CYCLE_BOUND).assert();
    let out = lint.get_output();
    assert!(
        out.status.code().is_some(),
        "lint ends by itself on a branching cycle, inside {CYCLE_BOUND:?}"
    );
    let report = format!("{}{}", stdout_of(&lint), stderr_of(&lint));
    assert!(report.contains("cycle-needs"), "{report}");
    assert!(!out.status.success(), "a cycle is a lint error: {report}");

    let stats = meshwork(&merged).arg("stats").timeout(CYCLE_BOUND).assert();
    assert!(
        stats.get_output().status.code() == Some(0),
        "stats ends by itself on a branching cycle: {}",
        stderr_of(&stats)
    );
}
