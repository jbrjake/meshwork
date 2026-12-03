// e2e part-file: capture-before-verifiable (mw-6wdpz1b). Included by e2e.rs.

/// mw-6wdpz1b (director-requested): a green `true` is worse than an honest
/// "not verifiable yet" — capture without a `verify:` stays legal, but the
/// task cannot START until its done-test exists, and ready/prime keep the
/// gap loud (needs-verify) so writing the verify stays the visible next
/// action. The lint warning (MW-E2) and `close --waive` are unchanged.
#[test]
fn needs_verify() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);

    // Capture without a verify is legal (ideas are cheaper than
    // implementations) — the task files fine.
    let out = meshwork(&repo).args(["add", "Idea only"]).assert().success();
    let id = stdout_of(&out).lines().next().unwrap().to_string();

    // …but it cannot start: writing the verify IS the first unit of work.
    let assert = meshwork(&repo).args(["start", &id]).assert().code(1);
    let err = stderr_of(&assert);
    assert!(err.contains(&id) && err.contains("verify"), "{err}");
    assert!(err.contains("needs-verify"), "names the state: {err}");
    let text = std::fs::read_to_string(task_file(&repo, &id)).unwrap();
    assert!(text.contains("status: open"), "refusal writes nothing: {text}");
    assert!(!text.contains("open\u{2192}doing"), "no log entry: {text}");

    // ready and prime surface the gap loudly.
    let ready = stdout_of(&meshwork(&repo).arg("ready").assert().success());
    let line = ready.lines().find(|l| l.contains(&id)).expect("ready row");
    assert!(line.contains("[needs-verify]"), "{ready}");
    let js = stdout_of(&meshwork(&repo).args(["ready", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["data"]["rows"][0]["needs_verify"], true, "{js}");
    let prime = stdout_of(&meshwork(&repo).arg("prime").assert().success());
    assert!(prime.contains("needs-verify"), "{prime}");

    // A hand-edited verify: line (the pre-set-fields path) unlocks start.
    let path = task_file(&repo, &id);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace("status: open", "status: open\nverify: \"true\""),
    )
    .unwrap();
    meshwork(&repo).args(["start", &id]).assert().success();

    // Verified tasks carry no annotation anywhere.
    let id2 = add_task(&repo, "Proper");
    let ready = stdout_of(&meshwork(&repo).arg("ready").assert().success());
    let line = ready.lines().find(|l| l.contains(&id2)).expect("ready row");
    assert!(!line.contains("needs-verify"), "{ready}");
    let js = stdout_of(&meshwork(&repo).args(["ready", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["data"]["rows"][0]["needs_verify"], false, "{js}");
}

/// The status comes before the red-check: `start` on a task already
/// doing — another claimant's, refused; the caller's own, told so — or done
/// in the archive, runs nothing. A `run cargo test` verify would otherwise
/// build for minutes ahead of the answer.
#[test]
fn start_refuses_status_before_red_check() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let marker = repo.join("red-check-ran");
    let id = add_id(&repo, &["add", "Twice", "--verify", "touch red-check-ran"]);
    meshwork(&repo).args(["start", &id]).assert().success();
    assert!(marker.is_file(), "the first start red-checks in a trusted clone");
    std::fs::remove_file(&marker).unwrap();

    let assert = meshwork(&repo)
        .args(["start", &id, "--as", "someone else"])
        .assert()
        .code(1);
    let err = stderr_of(&assert);
    assert!(err.contains("status is doing"), "{err}");
    assert!(!err.contains("red-checking"), "nothing announced: {err}");
    assert!(!marker.exists(), "the verify ran before the refusal: {err}");

    let assert = meshwork(&repo).args(["start", &id]).assert().success();
    assert!(stdout_of(&assert).contains("is already doing"));
    assert!(!stderr_of(&assert).contains("red-checking"));
    assert!(!marker.exists(), "the verify ran for a task already held");

    meshwork(&repo).args(["close", &id]).assert().success();
    let _ = std::fs::remove_file(&marker);
    let assert = meshwork(&repo).args(["start", &id]).assert().code(1);
    let err = stderr_of(&assert);
    assert!(err.contains("status is done"), "{err}");
    assert!(!marker.exists(), "the verify ran before the refusal: {err}");
}

/// mw-175bn4c: a verify already green at start cannot detect the work.
/// The red-check is advisory (mw-kkvs8zq precedent: a warning is
/// behavior, no new surface) and executes only text this clone already
/// trusts (MW-E5) — untrusted verifies never run; the skip says so.
#[test]
fn verify_red_check() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);

    // Green at start: the warning names the class; the start proceeds.
    let green = add_id(&repo, &["add", "Green verify", "--verify", "true"]);
    let assert = meshwork(&repo).args(["start", &green]).assert().success();
    let err = stderr_of(&assert);
    assert!(err.contains("already green"), "{err}");

    // Red at start: armed — the check stays quiet.
    let red = add_id(&repo, &["add", "Red verify", "--verify", "false"]);
    let assert = meshwork(&repo).args(["start", &red]).assert().success();
    assert!(
        !stderr_of(&assert).contains("warning: red-check"),
        "armed verify draws no warning"
    );

    // Exit 127: close's shell can't even run it — say so, proceed.
    let broken = add_id(&repo, &["add", "Broken verify", "--verify", "no-such-cmd-mw175"]);
    let assert = meshwork(&repo).args(["start", &broken]).assert().success();
    let err = stderr_of(&assert);
    assert!(err.contains("127"), "{err}");

    // Untrusted text never executes — the skip is loud, the start
    // proceeds. Hand-edited verify stands in for merge arrival:
    // CLI-authored text is pre-approved (mw-2kgkn0j) and would run.
    let cold = add_id(&repo, &["add", "Cold clone"]);
    let cold_path = task_file(&repo, &cold);
    let text = std::fs::read_to_string(&cold_path).unwrap();
    std::fs::write(
        &cold_path,
        text.replace("status: open", "status: open\nverify: \"true\""),
    )
    .unwrap();
    let assert = meshwork(&repo)
        .env_remove("MESHWORK_TRUST")
        .args(["start", &cold])
        .assert()
        .success();
    let err = stderr_of(&assert);
    assert!(err.contains("red-check skipped"), "{err}");
    assert!(!err.contains("already green"), "did not execute: {err}");
}

/// An approved legacy-shell verify red-checks under the same wall clock
/// as a DSL `run`: a notice says the check may build before it starts,
/// a hang dies at the clock and is reported as a warning, and the start
/// still transitions — the agent never sees silence, never hand-flips.
#[test]
fn start_redcheck_shell_timeout() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let slow = add_id(&repo, &["add", "Slow verify", "--verify", "sleep 30"]);
    let started = std::time::Instant::now();
    let assert = meshwork(&repo)
        .env("MESHWORK_RUN_TIMEOUT", "1")
        .args(["start", &slow])
        .assert()
        .success();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "the clock must cut the hang, not wait it out"
    );
    let err = stderr_of(&assert);
    assert!(err.contains("note: red-checking"), "notice precedes the run: {err}");
    assert!(err.contains("may build"), "{err}");
    assert!(err.contains("did not finish within 1s"), "timeout is a warning: {err}");
    let text = std::fs::read_to_string(task_file(&repo, &slow)).unwrap();
    assert!(text.contains("status: doing"), "the start still transitions: {text}");

    // The DSL run path says the same thing before it starts (its wall
    // clock is the executor's own, pinned by verify_dsl::exec_timeout_kills).
    let dsl = add_id(&repo, &["add", "DSL run", "--verify", "run cargo fmt"]);
    let assert = meshwork(&repo)
        .env("MESHWORK_RUN_TIMEOUT", "1")
        .args(["start", &dsl])
        .assert()
        .success();
    let err = stderr_of(&assert);
    assert!(err.contains("note: red-checking"), "{err}");
    assert!(err.contains("up to 1s"), "{err}");
}

/// mw-68tg7wa: native predicates are pure reads, so the red-check runs
/// them on a verify this clone never approved — a hand-edit standing in
/// for a merge arrival — while a hand-edited `run` stays gated with a loud
/// skip; and `close --approve` on text this clone has never seen prints
/// that text before recording anything.
#[test]
fn start_redcheck_runs_native_dsl_unapproved() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    std::fs::write(repo.join("README.md"), "hello\n").unwrap();
    let hand_edit = |id: &str, verify: &str| {
        let path = task_file(&repo, id);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(
            &path,
            text.replace("status: open", &format!("status: open\nverify: {verify}")),
        )
        .unwrap();
    };

    let native = add_id(&repo, &["add", "Native, unapproved"]);
    hand_edit(&native, "exists README.md");
    let assert = meshwork(&repo)
        .env_remove("MESHWORK_TRUST")
        .args(["start", &native])
        .assert()
        .success();
    let err = stderr_of(&assert);
    assert!(err.contains("already green"), "a pure read runs unapproved: {err}");
    assert!(!err.contains("red-check skipped"), "{err}");

    let gated = add_id(&repo, &["add", "Run, unapproved"]);
    hand_edit(&gated, "run cargo fmt");
    let assert = meshwork(&repo)
        .env_remove("MESHWORK_TRUST")
        .args(["start", &gated])
        .assert()
        .success();
    assert!(stderr_of(&assert).contains("red-check skipped"), "{}", stderr_of(&assert));

    // --approve on never-seen text: the text is on screen before the record.
    let assert = meshwork(&repo)
        .env_remove("MESHWORK_TRUST")
        .args(["close", &gated, "--approve"])
        .assert();
    let out = stdout_of(&assert);
    assert!(out.contains(&format!("approving verify for {gated}")), "{out}");
    assert!(out.contains("verify: run cargo fmt"), "the text is echoed: {out}");
}
