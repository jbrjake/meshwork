// `set --label` adds a label to a task that exists and `set --unlabel`
// takes one off, so `labels:` never needs a hand-edit after `add`.

/// The task's labels as the store projects them, in file order.
fn set_label_labels(repo: &Path, id: &str) -> Vec<String> {
    let out = meshwork(repo).args(["show", id, "--json"]).assert().success();
    let json: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    json["data"]["labels"]
        .as_array()
        .map(|a| a.iter().map(|l| l.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn set_label_adds_and_unlabel_removes() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());
    let id = add_task(&repo, "Bare");

    // Onto a task with none, two at once, in flag order.
    let out = run(&["set", &id, "--label", "perf", "--label", "ui"]);
    assert_eq!(out, format!("{id} labels set\n"));
    assert_eq!(set_label_labels(&repo, &id), ["perf", "ui"]);
    assert!(file_text(&repo, &id).contains("labels: [perf, ui]\n"));

    // One the task carries is never written twice, and the verb says so.
    let before = file_text(&repo, &id);
    let out = run(&["set", &id, "--label", "perf"]);
    assert_eq!(out, format!("{id} labels: perf is already a label, nothing changed\n"));
    assert_eq!(file_text(&repo, &id), before);

    // Both in one call: one on, one off.
    let out = run(&["set", &id, "--label", "api", "--unlabel", "perf"]);
    assert_eq!(out, format!("{id} labels set\n"));
    assert_eq!(set_label_labels(&repo, &id), ["ui", "api"]);

    // The last one off takes the key with it.
    let json: serde_json::Value =
        serde_json::from_str(&run(&["set", &id, "--unlabel", "ui", "--unlabel", "api", "--json"]))
            .unwrap();
    assert_eq!(json["data"]["set"], serde_json::json!(["labels"]));
    assert!(!file_text(&repo, &id).contains("labels:"), "{}", file_text(&repo, &id));
    assert!(set_label_labels(&repo, &id).is_empty());

    // The store reads what was written.
    run(&["set", &id, "--label", "perf"]);
    let q = format!("SELECT label FROM labels WHERE id = '{id}'");
    assert_eq!(run(&["q", &q]), "label\nperf\n(1 rows)\n");
    let lint = run(&["lint", &id]);
    assert!(lint.contains(" 0 error(s)"), "{lint}");
}

#[test]
fn set_label_keeps_a_block_list_and_what_add_wrote() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());

    // Labels `add` wrote are kept.
    let id = add_id(&repo, &["add", "Labelled", "--verify", "true", "--label", "perf"]);
    run(&["set", &id, "--label", "ui"]);
    assert_eq!(set_label_labels(&repo, &id), ["perf", "ui"]);

    // A hand-written block list is read, and rewritten as one list.
    let path = task_file(&repo, &id);
    let text = std::fs::read_to_string(&path).unwrap();
    let block = text.replace("labels: [perf, ui]\n", "labels:\n  - perf\n  - ui\n");
    assert_ne!(block, text);
    std::fs::write(&path, block).unwrap();
    run(&["set", &id, "--unlabel", "perf", "--label", "api"]);
    assert_eq!(set_label_labels(&repo, &id), ["ui", "api"]);
    let text = file_text(&repo, &id);
    assert!(text.contains("labels: [ui, api]\n") && !text.contains("  - ui"), "{text}");
}

#[test]
fn set_label_refuses_before_it_writes() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_id(&repo, &["add", "Labelled", "--verify", "true", "--label", "perf"]);
    let before = file_text(&repo, &id);
    let refused = |args: &[&str]| {
        let out = meshwork(&repo).args(args).assert().failure();
        assert_eq!(file_text(&repo, &id), before, "a refused set writes nothing: {args:?}");
        stderr_of(&out)
    };

    // A label the task does not carry cannot come off, and nothing else in
    // the call lands either.
    let err = refused(&["set", &id, "--unlabel", "ui", "--seq", "5"]);
    assert!(err.contains("labels: ui is not among the task's labels"), "{err}");

    // On and off at once is no instruction.
    let err = refused(&["set", &id, "--label", "ui", "--unlabel", "ui"]);
    assert!(err.contains("--label and --unlabel both name ui"), "{err}");

    // A label is a word.
    for empty in ["", "  "] {
        let err = refused(&["set", &id, "--label", empty]);
        assert!(err.contains("a label cannot be empty"), "{err}");
    }
    let err = refused(&["set", &id, "--label", "a\u{1b}b"]);
    assert!(err.contains("label"), "{err}");

    // `--help` and the nothing-to-set refusal name both flags.
    let help = stdout_of(&meshwork(&repo).args(["set", "--help"]).assert().success());
    let err = refused(&["set", &id]);
    for flag in ["--label", "--unlabel"] {
        assert!(help.contains(flag), "{flag} in set --help:\n{help}");
        assert!(err.contains(flag), "{flag} in: {err}");
    }
}
