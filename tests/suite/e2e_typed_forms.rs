// Forms agents type whose intent is not in doubt: the dependency target as
// a second id, `start` on a task already in hand, `block` on a task that is
// already blocked. Each used to be a refusal and a second call.

#[test]
fn dep_takes_second_id_as_target() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let a = add_task(&repo, "A");
    let b = add_task(&repo, "B");
    let c = add_task(&repo, "C");
    let dep = |args: &[&str]| meshwork(&repo).arg("dep").args(args).assert();

    // `dep add A B` is `dep add A --needs B`, down to the line it prints.
    let out = stdout_of(&dep(&["add", &a, &b]).success());
    assert_eq!(out, format!("{a} --needs {b} added (now: [{b}])\n"));
    assert!(file_text(&repo, &a).contains(&format!("needs: [{b}]")));

    // The same guardrails stand behind either spelling.
    let err = stderr_of(&dep(&["add", &a, &a]).failure());
    assert!(err.contains("cannot need itself"), "{err}");
    let err = stderr_of(&dep(&["add", &a, &b]).failure());
    assert!(err.contains("already needs"), "{err}");
    let err = stderr_of(&dep(&["add", &a, "wo-none"]).failure());
    assert!(err.contains("not found"), "{err}");

    // Both spellings at once: fine when they agree, refused when they name
    // two tasks — one edge per call.
    let out = stdout_of(&dep(&["add", &a, &c, "--needs", &c]).success());
    assert_eq!(out, format!("{a} --needs {c} added (now: [{b}, {c}])\n"));
    let err = stderr_of(&dep(&["rm", &a, &b, "--needs", &c]).failure());
    assert!(err.contains("two targets") && err.contains(&b) && err.contains(&c), "{err}");
    assert!(file_text(&repo, &a).contains(&format!("needs: [{b}, {c}]")));

    // `dep rm A B`, the same way.
    let out = stdout_of(&dep(&["rm", &a, &b]).success());
    assert_eq!(out, format!("{a} --needs {b} removed (now: [{c}])\n"));

    // No target is still a refusal, and it shows the short form.
    let err = stderr_of(&dep(&["add", &a]).failure());
    assert!(err.contains(&format!("meshwork dep add {a} <id>")), "{err}");

    // The usage line says so.
    for verb in ["add", "rm"] {
        let help = stdout_of(&dep(&[verb, "--help"]).success());
        assert!(help.contains("<A> [B]"), "dep {verb} --help:\n{help}");
        assert!(help.contains("--needs <ID>"), "dep {verb} --help:\n{help}");
    }
}

#[test]
fn start_on_held_task_says_so_and_exits_zero() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_task(&repo, "Held");

    as_session(&repo, S1, &["start", &id]);
    let before = file_text(&repo, &id);

    // The session that holds it starts it again: told so, exit 0, nothing
    // written, and no verify run to find that out.
    let again = meshwork(&repo)
        .env("MESHWORK_AUTHOR", S1)
        .args(["start", &id])
        .assert()
        .success();
    assert_eq!(
        stdout_of(&again),
        format!("{id} is already doing \u{2014} claimed by {S1}; nothing changed\n")
    );
    assert!(!stderr_of(&again).contains("red-check"), "{}", stderr_of(&again));
    assert_eq!(before, file_text(&repo, &id));

    // `--as` names the same holder, like any start.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["start", &id, "--as", S1])
            .assert()
            .success(),
    );
    assert!(out.contains("is already doing"), "{out}");

    let out = as_session(&repo, S1, &["start", &id, "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"],
        serde_json::json!({ "id": id, "from": "doing", "to": "doing", "held": true }),
        "{out}"
    );

    // Another session's claim is another session's: refused, as before.
    let err = stderr_of(
        &meshwork(&repo)
            .env("MESHWORK_AUTHOR", S2)
            .args(["start", &id])
            .assert()
            .failure(),
    );
    assert!(err.contains("status is doing"), "{err}");
    assert_eq!(before, file_text(&repo, &id));

    // A doing task nobody claimed is nobody's to re-start.
    strip_default_author(&repo);
    let unclaimed = add_task(&repo, "Unclaimed");
    meshwork(&repo).args(["start", &unclaimed]).assert().success();
    assert!(!file_text(&repo, &unclaimed).contains("claimed-by"));
    let err = stderr_of(&meshwork(&repo).args(["start", &unclaimed]).assert().failure());
    assert!(err.contains("status is doing"), "{err}");
}

#[test]
fn block_on_blocked_replaces_reason() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_task(&repo, "Stuck");
    let block = |reason: &str| meshwork(&repo).args(["block", &id, "--reason", reason]).assert();

    block("waiting on the rig").success();
    assert!(file_text(&repo, &id).contains("blocked-reason: waiting on the rig\n"));

    // A second block is the reason moving on: replaced in the field, and
    // the log keeps both — the old one on its transition, the new one here.
    let out = stdout_of(&block("rig is in; waiting on calibration").success());
    assert_eq!(out, format!("{id} blocked \u{2014} reason replaced\n"));
    let text = file_text(&repo, &id);
    assert!(text.contains("status: blocked\n"), "{text}");
    assert!(
        text.contains("blocked-reason: rig is in; waiting on calibration\n"),
        "{text}"
    );
    assert!(text.contains("open\u{2192}blocked \u{2014} waiting on the rig\n"), "{text}");
    assert!(
        text.ends_with(" block reason replaced \u{2014} rig is in; waiting on calibration\n"),
        "{text}"
    );

    // The same reason again changes nothing and says so.
    let before = file_text(&repo, &id);
    let out = stdout_of(&block("rig is in; waiting on calibration").success());
    assert_eq!(out, format!("{id} is already blocked with that reason; nothing changed\n"));
    assert_eq!(before, file_text(&repo, &id));

    // It is one block, not two: the status never moved.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["q", &format!("SELECT blocks FROM facts WHERE id = '{id}'")])
            .assert()
            .success(),
    );
    assert_eq!(out, "blocks\n1\n(1 rows)\n");

    let out = stdout_of(
        &meshwork(&repo)
            .args(["block", &id, "--reason", "calibrated; waiting on sign-off", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"],
        serde_json::json!({
            "id": id, "from": "blocked", "to": "blocked",
            "reason": "calibrated; waiting on sign-off",
        }),
        "{out}"
    );

    // A finished task is still not blockable.
    meshwork(&repo).args(["reopen", &id]).assert().success();
    meshwork(&repo).args(["close", &id]).assert().success();
    let err = stderr_of(&block("too late").failure());
    assert!(err.contains("status is done"), "{err}");
}

/// `dep add` onto a live ask of this store says what the edge just held:
/// the dependent now waits on another repo, and `relates` is the edge if
/// the work can run today. It informs and never refuses — the edge is
/// written either way — and every other `dep` call prints the one line it
/// always did.
#[test]
fn dep_add_onto_ask_prints_what_it_held() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let on = |day: &str, args: &[&str]| {
        let mut cmd = meshwork(&repo);
        cmd.env("MESHWORK_TODAY", day).args(args);
        cmd.assert()
    };
    let add = |day: &str, args: &[&str]| {
        stdout_of(&on(day, args).success()).lines().next().unwrap().to_string()
    };
    let ask = add(
        "2026-09-01T10:00Z",
        &["add", "Expose the wakeup interval", "--to", "governor", "--verify", "true"],
    );
    let fix = add("2026-09-01T10:00Z", &["add", "Fix spill batch sizing", "--verify", "true"]);
    let relates = format!("`dep rm {fix} {ask}`, then `set {fix} --relates {ask}`");

    // An open dependent, the day the ask was filed.
    let out = stdout_of(&on("2026-09-01T11:00Z", &["dep", "add", &fix, "--needs", &ask]).success());
    assert_eq!(
        out,
        format!(
            "{fix} --needs {ask} added (now: [{ask}])\n\
             {fix} now waits on an ask to governor, filed today — it is held out of ready until \
             {ask} is done; if the work can run now, relates is the edge: {relates}\n"
        )
    );
    assert!(file_text(&repo, &fix).contains(&format!("needs: [{ask}]")));

    // Taking the edge off, and a target that is no ask: one line each.
    let out = stdout_of(&on("2026-09-01T11:00Z", &["dep", "rm", &fix, &ask]).success());
    assert_eq!(out, format!("{fix} --needs {ask} removed (now: [])\n"));
    let plain = add("2026-09-01T10:00Z", &["add", "Reproduce the cliff", "--verify", "true"]);
    let out = stdout_of(&on("2026-09-01T11:00Z", &["dep", "add", &fix, &plain]).success());
    assert_eq!(out, format!("{fix} --needs {plain} added (now: [{plain}])\n"));
    on("2026-09-01T11:00Z", &["dep", "rm", &fix, &plain]).success();

    // A dependent in hand, three days on, by the short form: it is doing,
    // and the line says it stays there.
    on("2026-09-01T11:00Z", &["start", &fix]).success();
    let out = stdout_of(&on("2026-09-04T10:00Z", &["dep", "add", &fix, &ask]).success());
    assert_eq!(
        out,
        format!(
            "{fix} --needs {ask} added (now: [{ask}])\n\
             {fix} now waits on an ask to governor, filed 3 days ago — it is doing and stays in \
             hand, held until {ask} is done; if the work can run now, relates is the edge: \
             {relates}\n"
        )
    );

    // `--json` carries the same facts beside `now`; null when nothing was held.
    on("2026-09-04T10:00Z", &["dep", "rm", &fix, &ask]).success();
    let out = stdout_of(&on("2026-09-02T10:00Z", &["dep", "add", &fix, &ask, "--json"]).success());
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["ask"],
        serde_json::json!({ "to": "governor", "age_days": 1, "dependent": "doing" }),
        "{out}"
    );
    let out = stdout_of(&on("2026-09-02T10:00Z", &["dep", "add", &fix, &plain, "--json"]).success());
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["data"]["ask"].is_null(), "{out}");

    // An ask addressed to a task of another repo names the repo; an ask
    // already closed holds nothing.
    let pointed = add(
        "2026-09-01T10:00Z",
        &["add", "Raise the cap", "--to", "governor#go-k9eeq4e", "--verify", "true"],
    );
    let other = add("2026-09-01T10:00Z", &["add", "Tune the default", "--verify", "true"]);
    let out = stdout_of(&on("2026-09-02T10:00Z", &["dep", "add", &other, &pointed]).success());
    assert!(
        out.contains(&format!("{other} now waits on an ask to governor, filed 1 day ago — ")),
        "{out}"
    );
    on("2026-09-02T10:00Z", &["close", &pointed]).success();
    let late = add("2026-09-02T10:00Z", &["add", "Use the cap", "--verify", "true"]);
    let out = stdout_of(&on("2026-09-02T11:00Z", &["dep", "add", &late, &pointed]).success());
    assert_eq!(out, format!("{late} --needs {pointed} added (now: [{pointed}])\n"));
}
