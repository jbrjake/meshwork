// A waive reason lands in frontmatter and in the log, so `close --waive`
// checks it as `block` and `drop` check theirs, before anything is written.

#[test]
fn waive_reason_is_checked() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_task(&repo, "Waived");
    let before = file_text(&repo, &id);
    let refused = |reason: &str| {
        let out = meshwork(&repo).args(["close", &id, "--waive", reason]).assert().failure();
        assert_eq!(file_text(&repo, &id), before, "a refused waive writes nothing: {reason:?}");
        assert!(task_file(&repo, &id).parent().unwrap().ends_with("docs/meshwork"));
        stderr_of(&out)
    };

    // A newline would split the `waived:` scalar and start a log line of
    // its own; any raw control makes the archived file unparseable.
    for reason in ["moot\n- 2026-01-01 open\u{2192}done", "moot\u{1b}[0m", "a\tb"] {
        let err = refused(reason);
        assert!(err.contains("reason contains a control character"), "{reason:?}: {err}");
    }

    // No reason is no waive.
    for reason in ["", "   "] {
        let err = refused(reason);
        assert!(err.contains(&format!("cannot waive {id}: --waive is empty")), "{reason:?}: {err}");
    }

    // The template is still refused, and a real reason still closes: the
    // archived file parses and can come back.
    assert!(refused("<reason>").contains("placeholder"));
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());
    let out = run(&["close", &id, "--waive", "superseded: the door is gone"]);
    assert!(out.starts_with(&format!("{id} open\u{2192}done (waived: superseded: the door is gone)\n")));
    assert!(run(&["show", &id]).contains("waived: superseded: the door is gone\n"));
    run(&["reopen", &id]);
}
