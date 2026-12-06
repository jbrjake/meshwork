// What `close` prints under its transition line: the work the closed task
// leaves behind — what was filed from it and is still open, what needed it
// and what each of those is now, and for an ask the local work linked to it.

/// `meshwork <args>` on a fixed day, first stdout line — the minted id.
fn add_on(repo: &Path, day: &str, args: &[&str]) -> String {
    let out = meshwork(repo)
        .env("MESHWORK_TODAY", day)
        .args(args)
        .assert()
        .success();
    stdout_of(&out).lines().next().unwrap().to_string()
}

#[test]
fn close_prints_what_it_leaves_behind() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let day = "2026-08-01";
    let add = |args: &[&str]| add_on(&repo, day, args);

    let origin = add(&["add", "Origin", "--verify", "true"]);
    let other = add(&["add", "Other prerequisite", "--verify", "true"]);
    // Filed from it: one open, one doing, one already done. Each list is in
    // queue order — `seq`, then age.
    let f_open = add(&[
        "add", "Follow-up one", "--from", &origin, "--seq", "10", "--verify", "true",
    ]);
    let f_doing = add(&[
        "add", "Follow-up two", "--from", &origin, "--seq", "20", "--verify", "true",
    ]);
    let f_done = add(&["add", "Follow-up three", "--from", &origin, "--verify", "true"]);
    meshwork(&repo).args(["start", &f_doing]).assert().success();
    meshwork(&repo).args(["close", &f_done]).assert().success();
    // Needed it: one it alone held back, one with two more needs — a local
    // one and one in a repo this store cannot see — and one blocked.
    let d_ready = add(&[
        "add", "Dependent one", "--needs", &origin, "--seq", "30", "--verify", "true",
    ]);
    let d_waits = add(&[
        "add", "Dependent two", "--needs", &origin, "--needs", &other, "--needs", "far#fa-1",
        "--seq", "40", "--verify", "true",
    ]);
    let d_blocked = add(&[
        "add", "Dependent three", "--needs", &origin, "--seq", "50", "--verify", "true",
    ]);
    meshwork(&repo)
        .args(["block", &d_blocked, "--reason", "no paint"])
        .assert()
        .success();

    let out = stdout_of(
        &meshwork(&repo)
            .env("MESHWORK_TODAY", "2026-08-13")
            .args(["close", &origin])
            .assert()
            .success(),
    );
    assert_eq!(
        out,
        format!(
            "{origin} open→done (verify exit 0)\n\
             filed from it, still open (2):\n\
             \x20 {f_open}  Follow-up one\n\
             \x20 {f_doing}  Follow-up two  [doing]\n\
             needed it (3):\n\
             \x20 {d_ready}  Dependent one  [ready as of now — open 12 days]\n\
             \x20 {d_waits}  Dependent two  [still waits on far#fa-1, {other}]\n\
             \x20 {d_blocked}  Dependent three  [blocked]\n"
        )
    );

    // The other prerequisite's close finds the same dependent one need
    // shorter, and still not ready: the far repo's task is out of sight.
    let out = stdout_of(&meshwork(&repo).args(["close", &other]).assert().success());
    assert_eq!(
        out,
        format!(
            "{other} open→done (verify exit 0)\n\
             needed it (1):\n\
             \x20 {d_waits}  Dependent two  [still waits on far#fa-1]\n"
        )
    );

    // Nothing left behind, nothing more printed — on a waived close too.
    let out = stdout_of(&meshwork(&repo).args(["close", &f_doing]).assert().success());
    assert_eq!(out, format!("{f_doing} doing→done (verify exit 0)\n"));
    let out = stdout_of(
        &meshwork(&repo)
            .args(["close", &f_open, "--waive", "superseded"])
            .assert()
            .success(),
    );
    assert_eq!(out, format!("{f_open} open→done (waived: superseded)\n"));
}

/// Closing an ask names the local work that waited on it: the dependents
/// like any close, and the tasks joined to it by `relates` in either
/// direction — the work that has yet to take the answer in.
#[test]
fn close_of_an_ask_names_the_work_linked_to_it() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add = |args: &[&str]| add_on(&repo, "2026-08-01", args);

    let linked_from = add(&["add", "Cited by the ask", "--seq", "10", "--verify", "true"]);
    let ask = add(&[
        "add", "Ask for the hinge spec", "--to", "wyndam", "--relates", &linked_from, "--verify",
        "true",
    ]);
    let linked_to = add(&[
        "add", "Cites the ask", "--relates", &ask, "--seq", "20", "--verify", "true",
    ]);
    let closed = add(&["add", "Cited, and done", "--relates", &ask, "--verify", "true"]);
    meshwork(&repo).args(["close", &closed]).assert().success();
    let needs = add(&["add", "Waits for the answer", "--needs", &ask, "--verify", "true"]);

    let out = stdout_of(
        &meshwork(&repo)
            .env("MESHWORK_TODAY", "2026-08-02")
            .args(["close", &ask, "--waive", "answered upstream"])
            .assert()
            .success(),
    );
    assert_eq!(
        out,
        format!(
            "{ask} open→done (waived: answered upstream)\n\
             needed it (1):\n\
             \x20 {needs}  Waits for the answer  [ready as of now — open 1 day]\n\
             linked to this ask, yet to take its answer in (2):\n\
             \x20 {linked_from}  Cited by the ask\n\
             \x20 {linked_to}  Cites the ask\n"
        )
    );
}

/// `--json` carries the same three lists, empty when there is nothing, and
/// a title's control characters never reach the terminal.
#[test]
fn close_leaves_json_and_sanitized_text() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add = |args: &[&str]| add_on(&repo, "2026-08-01", args);

    let origin = add(&["add", "Origin", "--verify", "true"]);
    let dependent = add(&["add", "Dependent", "--needs", &origin, "--verify", "true"]);
    let spawned = add(&["add", "Spawned", "--from", &origin, "--verify", "true"]);
    // A title cannot be minted with a control character; one that arrives
    // by merge can carry it.
    let file = task_file(&repo, &spawned);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("title: Spawned", "title: \"Spa\\ewned\"")).unwrap();

    let lone = add(&["add", "Lone", "--verify", "true"]);
    let out = stdout_of(
        &meshwork(&repo)
            .args(["close", &lone, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["leaves"],
        serde_json::json!({ "filed_from": [], "needed_by": [], "ask_linked": [] }),
        "{out}"
    );

    let out = stdout_of(
        &meshwork(&repo)
            .env("MESHWORK_TODAY", "2026-08-04")
            .args(["close", &origin, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["leaves"],
        serde_json::json!({
            "filed_from": [{ "id": spawned, "title": "Spa\u{1b}wned", "status": "open" }],
            "needed_by": [{
                "id": dependent, "title": "Dependent", "status": "open",
                "ready": true, "age_days": 3, "waits_on": [],
            }],
            "ask_linked": [],
        }),
        "{out}"
    );

    // The text seam strips the escape.
    let again = add(&["add", "Again", "--verify", "true"]);
    let spawned_again = add(&["add", "Spawned again", "--from", &again, "--verify", "true"]);
    let file = task_file(&repo, &spawned_again);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replace("title: Spawned again", "title: \"Spa\\ewned again\""),
    )
    .unwrap();
    let out = stdout_of(&meshwork(&repo).args(["close", &again]).assert().success());
    assert!(out.contains(&format!("  {spawned_again}  Spawned again\n")), "{out:?}");
    assert!(!out.contains('\u{1b}'), "{out:?}");
}

/// A verify runs for minutes, and other sessions write to the task while
/// it does. `close` applies its edit to the file as it is when the verify
/// returns: a comment made mid-verify survives a pass and a failed
/// attempt alike, and a handoff set mid-verify survives the failed one.
/// The verify here is the other session: it runs the verbs itself.
#[test]
fn close_keeps_writes_made_during_the_verify() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let bin = assert_cmd::cargo::cargo_bin("meshwork");
    let bin = bin.display();

    let passing = add_task(&repo, "Passes");
    let verify = format!("{bin} comment {passing} written-mid-verify");
    meshwork(&repo).args(["set", &passing, "--verify", &verify]).assert().success();
    meshwork(&repo).args(["close", &passing]).assert().success();
    let closed = std::fs::read_to_string(task_file(&repo, &passing)).unwrap();
    assert!(closed.contains("] written-mid-verify\n"), "the comment survives the close:\n{closed}");
    assert!(closed.contains("status: done") && closed.contains("→done — verify exit 0"), "{closed}");

    let failing = add_task(&repo, "Fails");
    let verify = format!(
        "{bin} comment {failing} written-mid-verify && {bin} set {failing} --handoff later-voice && false"
    );
    meshwork(&repo).args(["set", &failing, "--verify", &verify]).assert().success();
    meshwork(&repo).args(["close", &failing]).assert().failure();
    let open = std::fs::read_to_string(task_file(&repo, &failing)).unwrap();
    assert!(open.contains("] written-mid-verify\n"), "the comment survives the attempt:\n{open}");
    assert!(open.contains("\nhandoff: ") && open.contains(" handoff by "), "the handoff survives the attempt:\n{open}");
    assert!(open.contains("close attempt — verify exit 1"), "{open}");
    assert_eq!(open.matches("## log").count(), 1, "{open}");
}
