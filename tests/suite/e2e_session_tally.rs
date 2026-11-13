// A session's own filing and closing, visible at the moment of each: the
// question `add --from` asks about a task in hand, and the tally `add` and
// `close` end with for the session author (`MESHWORK_AUTHOR`).

const S1: &str = "claude (s1)";
const S2: &str = "claude (s2)";

/// `meshwork <args>` as session `author`; stdout.
fn as_session(repo: &Path, author: &str, args: &[&str]) -> String {
    stdout_of(
        &meshwork(repo)
            .env("MESHWORK_AUTHOR", author)
            .args(args)
            .assert()
            .success(),
    )
}

/// The id a single `add` printed.
fn first_line(out: &str) -> String {
    out.lines().next().unwrap().to_string()
}

const STEP: &str = "is this a step of it? Finish it there, or keep the new task if it is separate work";

#[test]
fn add_from_task_in_hand_asks_if_it_is_a_step() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let parent = add_task(&repo, "Parent");

    // From a task nobody holds: the id and the path, as ever.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "Found on the way", "--from", &parent, "--verify", "true"])
            .assert()
            .success(),
    );
    assert_eq!(out.lines().count(), 2, "{out}");

    // From a task that is doing: one more line, and the task is filed all
    // the same — the line informs, it never refuses.
    meshwork(&repo).args(["start", &parent]).assert().success();
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "A last step", "--from", &parent, "--verify", "true"])
            .assert()
            .success(),
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert_eq!(lines[2], format!("from {parent}, which is doing — {STEP}."));
    assert!(task_file(&repo, lines[0]).exists());

    // From a task this session closed: the same question, in the past.
    as_session(&repo, S1, &["close", &parent]);
    let out = as_session(
        &repo,
        S1,
        &["add", "What was left", "--from", &parent, "--verify", "true"],
    );
    assert!(
        out.contains(&format!(
            "from {parent}, which this session closed — was this a step of it? Reopen it and \
             finish there, or keep the new task if it is separate work.\n"
        )),
        "{out}"
    );
    // Another session, or none, filing from the same closed task is asked
    // nothing: provenance from finished work is the ordinary case.
    let out = as_session(
        &repo,
        S2,
        &["add", "Later idea", "--from", &parent, "--verify", "true"],
    );
    assert!(!out.contains("step of it"), "{out}");
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "Much later", "--from", &parent, "--verify", "true"])
            .assert()
            .success(),
    );
    assert_eq!(out.lines().count(), 2, "{out}");

    // A batch asks once per task in hand, with how many it filed from it.
    let held = add_task(&repo, "Held");
    meshwork(&repo).args(["start", &held]).assert().success();
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "--batch", "-"])
            .write_stdin(format!(
                "---\ntitle: One\nfrom: {held}\nverify: \"true\"\n---\n\
                 ---\ntitle: Two\nfrom: {held}\nverify: \"true\"\n---\n\
                 ---\ntitle: Three\nverify: \"true\"\n---\n"
            ))
            .assert()
            .success(),
    );
    assert_eq!(
        out.lines().last().unwrap(),
        format!(
            "2 filed from {held}, which is doing — are these steps of it? Finish them there, or \
             keep the new tasks if they are separate work."
        ),
        "{out}"
    );

    // `--json` names the task in hand and how it is held.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "Json step", "--from", &held, "--verify", "true", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["from_in_hand"],
        serde_json::json!([{ "id": held, "held": "doing", "filed": 1 }]),
        "{out}"
    );
}

#[test]
fn session_tally_on_add_and_close() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);

    // No session author: no tally, and the log line is the bare form.
    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "Nobody's", "--verify", "true"])
            .assert()
            .success(),
    );
    assert_eq!(out.lines().count(), 2, "{out}");
    let nobody = first_line(&out);
    let file = std::fs::read_to_string(task_file(&repo, &nobody)).unwrap();
    assert!(file.ends_with(" created\n"), "{file}");

    // A session author: the log says who, and the last line counts.
    let out = as_session(&repo, S1, &["add", "First", "--verify", "true"]);
    let first = first_line(&out);
    assert_eq!(out.lines().last().unwrap(), "this session: 1 filed, 0 closed");
    let file = std::fs::read_to_string(task_file(&repo, &first)).unwrap();
    assert!(file.ends_with(&format!(" created by {S1}\n")), "{file}");
    let out = as_session(&repo, S1, &["add", "Second", "--verify", "true"]);
    let second = first_line(&out);
    assert_eq!(out.lines().last().unwrap(), "this session: 2 filed, 0 closed");

    // `close` counts too, and records the closer ahead of the anchor.
    let out = as_session(&repo, S1, &["close", &first]);
    assert_eq!(
        out,
        format!("{first} open→done (verify exit 0)\nthis session: 2 filed, 1 closed\n")
    );
    let file = std::fs::read_to_string(task_file(&repo, &first)).unwrap();
    assert!(
        file.ends_with(&format!(" open→done — verify exit 0 — closed by {S1}\n")),
        "{file}"
    );
    // Closed twice by one session is one task closed.
    as_session(&repo, S1, &["reopen", &first]);
    let out = as_session(&repo, S1, &["close", &first, "--waive", "checked by hand"]);
    assert_eq!(out.lines().last().unwrap(), "this session: 2 filed, 1 closed");
    let file = std::fs::read_to_string(task_file(&repo, &first)).unwrap();
    assert!(
        file.ends_with(&format!(" open→done — waived: checked by hand — closed by {S1}\n")),
        "{file}"
    );

    // Another session counts its own; a close of someone else's filing is
    // a close of theirs.
    let out = as_session(&repo, S2, &["close", &second]);
    assert_eq!(out.lines().last().unwrap(), "this session: 0 filed, 1 closed");
    // A close with no session author says nothing and records nobody.
    let out = stdout_of(&meshwork(&repo).args(["close", &nobody]).assert().success());
    assert_eq!(out, format!("{nobody} open→done (verify exit 0)\n"));

    // A batch prints the tally once, after everything it filed.
    let out = stdout_of(
        &meshwork(&repo)
            .env("MESHWORK_AUTHOR", S1)
            .args(["add", "--batch", "-"])
            .write_stdin(
                "---\ntitle: Three\nverify: \"true\"\n---\n---\ntitle: Four\nverify: \"true\"\n---\n",
            )
            .assert()
            .success(),
    );
    assert_eq!(out.matches("this session:").count(), 1, "{out}");
    assert_eq!(out.lines().last().unwrap(), "this session: 4 filed, 1 closed");
    let batch_id = first_line(&out);
    let file = std::fs::read_to_string(task_file(&repo, &batch_id)).unwrap();
    assert!(file.ends_with(&format!(" created by {S1}\n")), "{file}");

    // `--json` carries the counts; a dry run files nothing and counts nothing.
    let out = as_session(&repo, S1, &["add", "Five", "--verify", "true", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["session"],
        serde_json::json!({ "filed": 5, "closed": 1 }),
        "{out}"
    );
    let out = as_session(&repo, S1, &["add", "Six", "--verify", "true", "--dry-run"]);
    assert!(!out.contains("this session:"), "{out}");

    // The creation stamp is provenance, not news: prime does not quote it.
    let prime = as_session(&repo, S1, &["prime"]);
    assert!(!prime.contains("created by"), "{prime}");
}
