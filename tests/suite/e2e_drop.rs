// What `drop` says and asks for: the way back under every drop, and a
// reason before it takes work out of someone's hands or out of another
// repo's inbox.

/// `drop` ends with the way back, and says what it dropped out from under:
/// a task in hand, an ask another repo's inbox shows. `reopen` takes the
/// dropped task back to open, out of the archive.
#[test]
fn drop_prints_the_way_back() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let drop = |args: &[&str]| stdout_of(&meshwork(&repo).arg("drop").args(args).assert().success());

    // An open task: the transition line, then the way back.
    let plain = add_task(&repo, "Not worth doing");
    assert_eq!(
        drop(&[&plain]),
        format!("{plain} open→dropped\nway back: `reopen {plain}`\n")
    );

    // A task in hand names who held it.
    let held = add_task(&repo, "Half done");
    meshwork(&repo)
        .args(["start", &held, "--as", "maya"])
        .assert()
        .success();
    assert_eq!(
        drop(&[&held, "--reason", "superseded by the rewrite"]),
        format!(
            "{held} doing→dropped\nit was doing — claimed by maya\nway back: `reopen {held}`\n"
        )
    );

    // An ask names the repo whose inbox showed it.
    let ask = add_id(
        &repo,
        &["add", "Expose the knob", "--to", "governor#go-k9eeq4e", "--verify", "true"],
    );
    assert_eq!(
        drop(&[&ask, "--reason", "they shipped it another way"]),
        format!(
            "{ask} open→dropped\nit was an ask to governor — withdrawn from that repo's inbox\n\
             way back: `reopen {ask}`\n"
        )
    );

    // `--json` carries the repo, null for a task that was no ask.
    let other = add_id(&repo, &["add", "Raise the cap", "--to", "governor", "--verify", "true"]);
    let out = drop(&[&other, "--reason", "not needed", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["data"]["ask_to"], "governor", "{out}");
    assert_eq!(v["data"]["from"], "open", "{out}");
    let bare = add_task(&repo, "Also not worth doing");
    let out = drop(&[&bare, "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["data"]["ask_to"].is_null(), "{out}");

    // The way back works: dropped → open, the file out of the archive, the
    // reason still in the log, no claim carried over.
    assert!(task_file(&repo, &held).to_string_lossy().contains("/archive/"));
    let out = stdout_of(&meshwork(&repo).args(["reopen", &held]).assert().success());
    assert_eq!(out, format!("{held} dropped→open\n"));
    let path = task_file(&repo, &held);
    assert!(!path.to_string_lossy().contains("/archive/"), "{}", path.display());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("status: open"), "{text}");
    assert!(text.contains("doing→dropped — superseded by the rewrite"), "{text}");
    assert!(text.contains("dropped→open"), "{text}");
    assert!(!text.contains("claimed-by"), "{text}");

    // The other transitions print no way back.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["block", &held, "--reason", "waiting on the frame"])
            .assert()
            .success(),
    );
    assert_eq!(out, format!("{held} open→blocked\n"));
}

/// A task in hand, and an ask another repo can see, are not dropped
/// without a word: `drop` without `--reason` is refused, the refusal names
/// the flag, and nothing is written. Every other drop stays bare-legal.
#[test]
fn drop_of_doing_or_ask_requires_reason() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let refused = |id: &str| stderr_of(&meshwork(&repo).args(["drop", id]).assert().failure());

    // Doing.
    let held = add_task(&repo, "Half done");
    meshwork(&repo).args(["start", &held]).assert().success();
    let err = refused(&held);
    assert!(
        err.contains(&format!(
            "cannot drop {held} without --reason: it is doing — drop {held} --reason \"<why it stops>\""
        )),
        "{err}"
    );
    let text = file_text(&repo, &held);
    assert!(text.contains("status: doing") && !text.contains("dropped"), "{text}");
    assert!(!task_file(&repo, &held).to_string_lossy().contains("/archive/"));

    // An ask, open or blocked.
    let ask = add_id(&repo, &["add", "Expose the knob", "--to", "governor", "--verify", "true"]);
    let err = refused(&ask);
    assert!(
        err.contains(&format!(
            "cannot drop {ask} without --reason: it is an ask to governor — drop {ask} --reason \
             \"<why it stops>\""
        )),
        "{err}"
    );
    meshwork(&repo)
        .args(["block", &ask, "--reason", "waiting on their release"])
        .assert()
        .success();
    assert!(refused(&ask).contains("without --reason"));
    assert!(file_text(&repo, &ask).contains("status: blocked"));

    // Both at once: one refusal, both facts.
    let both = add_id(&repo, &["add", "Raise the cap", "--to", "governor", "--verify", "true"]);
    meshwork(&repo).args(["start", &both]).assert().success();
    let err = refused(&both);
    assert!(err.contains("it is doing and it is an ask to governor — drop "), "{err}");

    // With the reason, each goes, and the reason is on the log entry.
    for (id, from) in [(&held, "doing"), (&ask, "blocked"), (&both, "doing")] {
        meshwork(&repo)
            .args(["drop", id, "--reason", "the plan changed"])
            .assert()
            .success();
        let text = file_text(&repo, id);
        assert!(text.contains(&format!("{from}→dropped — the plan changed")), "{text}");
    }

    // A bare drop of an open or a blocked task that is no ask stays legal.
    let open = add_task(&repo, "Self-evident");
    meshwork(&repo).args(["drop", &open]).assert().success();
    let blocked = add_task(&repo, "Stuck and pointless");
    meshwork(&repo)
        .args(["block", &blocked, "--reason", "no one needs it"])
        .assert()
        .success();
    meshwork(&repo).args(["drop", &blocked]).assert().success();

    // A task that cannot be dropped at all is refused for its status, with
    // or without the flag — the reason is not asked for first.
    let done = add_id(&repo, &["add", "Shipped", "--to", "governor", "--verify", "true"]);
    meshwork(&repo).args(["close", &done]).assert().success();
    let err = refused(&done);
    assert!(err.contains("status is done") && !err.contains("--reason"), "{err}");
}
