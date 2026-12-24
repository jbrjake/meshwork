// A question only the director can answer is state, not prose: `block --director`
// records it in a field of its own, `prime` leads with it ahead of the inbox
// and `next →` as something to put to the director, the queue passes over it,
// and `reopen --answer` records the reply in the director's words and releases
// the task.

const PUT_TO_DIRECTOR: &str = "questions to put to the director before any other work";
const RECORDS_THE_REPLY: &str = "reopen <id> --answer \"<their words>\" records the reply:";

#[test]
fn block_director_question_leads_prime() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add = |title: &str, seq: &str| {
        let args = ["add", title, "--seq", seq, "--verify", "true"];
        first_line(&on_day(&repo, "2026-08-01", None, &args))
    };
    let held = add("Pick the batch surface", "10");
    let next = add("Up next", "20");

    // Nothing is held: prime has no such block.
    let out = on_day(&repo, "2026-08-01", Some(S1), &["prime"]);
    assert!(!out.contains(PUT_TO_DIRECTOR), "no question, no block:\n{out}");

    // The block. The question is a field of its own; the reason says what
    // kind of block this is, so a blocked task still always has one; the log
    // line carries the question.
    let block = ["block", &held, "--director", "Flag or reserved label?"];
    let out = on_day(&repo, "2026-08-02", Some(S1), &block);
    assert_eq!(
        out,
        format!(
            "{held} open\u{2192}blocked \u{2014} a question for the director\n\
             prime leads with it until it is answered: reopen {held} --answer \"<their words>\"\n"
        )
    );
    let text = file_text(&repo, &held);
    assert!(text.contains("status: blocked\n"), "{text}");
    assert!(text.contains("director-question: Flag or reserved label?\n"), "{text}");
    assert!(text.contains("blocked-reason: a question for the director\n"), "{text}");
    assert!(
        text.contains(
            "open\u{2192}blocked \u{2014} a question for the director: Flag or reserved label?\n"
        ),
        "{text}"
    );

    // Another session, three days on: the question leads, above `next →`,
    // worded as what to do with it; `next →` and `ready` pass over the task.
    let out = on_day(&repo, "2026-08-05", Some(S2), &["prime"]);
    let top = line_at(&out, &format!("{PUT_TO_DIRECTOR} (1) \u{2014} {RECORDS_THE_REPLY}"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[top + 1], format!("- {held} [3d] Flag or reserved label?"), "{out}");
    assert_eq!(lines[top + 2], format!("next \u{2192} {next} Up next"), "{out}");
    assert!(
        out.contains(&format!("- blocked {held} Pick the batch surface \u{2014} a question for the director")),
        "the weather names the task:\n{out}"
    );
    let ready = on_day(&repo, "2026-08-05", None, &["ready"]);
    assert_eq!(
        ready,
        format!("{next}  Up next  (ready 4d)\n"),
        "the queue passes over a held task"
    );

    // The same rows for a program, uncapped.
    let json: serde_json::Value =
        serde_json::from_str(&on_day(&repo, "2026-08-05", None, &["prime", "--json"])).unwrap();
    assert_eq!(
        json["data"]["director_questions"],
        serde_json::json!([{
            "id": held, "title": "Pick the batch surface",
            "question": "Flag or reserved label?", "since": "2026-08-02", "age_days": 3,
        }])
    );

    // `show` and `blocked` carry the question; `q` can ask for it.
    let show = on_day(&repo, "2026-08-05", None, &["show", &held]);
    assert!(show.contains("director-question: Flag or reserved label?\n"), "{show}");
    let blocked = on_day(&repo, "2026-08-05", None, &["blocked"]);
    assert!(blocked.contains("  director: Flag or reserved label?\n"), "{blocked}");
    let q = ["q", "SELECT id FROM tasks WHERE director_question IS NOT NULL"];
    assert_eq!(on_day(&repo, "2026-08-05", None, &q), format!("id\n{held}\n(1 rows)\n"));

    // A plain reopen would release the task with the question unanswered:
    // refused, naming the flag, and nothing is written.
    let refused = meshwork(&repo).args(["reopen", &held]).assert().failure();
    let err = stderr_of(&refused);
    assert!(
        err.contains(&format!(
            "cannot reopen {held}: it holds a question for the director \u{2014} put it to them, \
             then: reopen {held} --answer \"<their words>\""
        )),
        "{err}"
    );
    assert_eq!(file_text(&repo, &held), text, "a refused reopen writes nothing");

    // The template is not an answer, and neither is nothing.
    for empty in ["<their words>", "  "] {
        let refused = meshwork(&repo)
            .env("MESHWORK_AUTHOR", S2)
            .args(["reopen", &held, "--answer", empty])
            .assert()
            .failure();
        assert!(stderr_of(&refused).contains("--answer"), "{empty:?}");
    }
    assert_eq!(file_text(&repo, &held), text);

    // The answer, in the director's words: a quoted comment by the session
    // that heard it, the question gone from the fields, the task open and
    // back at the head of the queue.
    let answer = ["reopen", &held, "--answer", "the flag, block --director"];
    let out = on_day(&repo, "2026-08-06", Some(S2), &answer);
    assert_eq!(out, format!("{held} blocked\u{2192}open \u{2014} director answered\n"));
    let text = file_text(&repo, &held);
    assert!(text.contains("status: open\n"), "{text}");
    assert!(!text.contains("director-question:"), "{text}");
    assert!(text.contains("blocked\u{2192}open \u{2014} director answered\n"), "{text}");
    assert!(
        text.ends_with(&format!(
            "[{S2}] director, asked \"Flag or reserved label?\": \"the flag, block --director\"\n"
        )),
        "{text}"
    );
    let out = on_day(&repo, "2026-08-06", Some(S2), &["prime"]);
    assert!(!out.contains(PUT_TO_DIRECTOR), "answered, so no block:\n{out}");
    assert!(out.contains(&format!("next \u{2192} {held} Pick the batch surface")), "{out}");

    // An answer needs a question to answer.
    let refused = meshwork(&repo)
        .env("MESHWORK_AUTHOR", S2)
        .args(["reopen", &next, "--answer", "yes"])
        .assert()
        .failure();
    assert!(stderr_of(&refused).contains("holds no question for the director"));
}

/// The question moves on like a reason does: a second `block --director`
/// replaces it, a `--reason` beside it is kept as prose, and a task that
/// leaves `blocked` any other way takes no question with it.
#[test]
fn block_director_question_replaced_and_released() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_task(&repo, "Pick the batch surface");
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());

    // Both at once: the reason is the prose, the question the state.
    let out = run(&["block", &id, "--reason", "two designs stand", "--director", "Flag or label?"]);
    assert!(out.starts_with(&format!("{id} open\u{2192}blocked \u{2014} a question for the director\n")));
    let text = file_text(&repo, &id);
    assert!(text.contains("blocked-reason: two designs stand\n"), "{text}");
    assert!(text.contains("director-question: Flag or label?\n"), "{text}");
    assert!(
        text.contains("\u{2014} two designs stand \u{2014} a question for the director: Flag or label?\n"),
        "{text}"
    );

    // A second `--director` is the question moving on; the reason stands.
    let out = run(&["block", &id, "--director", "Flag, label, or both?"]);
    assert_eq!(out, format!("{id} blocked \u{2014} question for the director replaced\n"));
    let text = file_text(&repo, &id);
    assert!(text.contains("director-question: \"Flag, label, or both?\"\n"), "{text}");
    assert!(text.contains("blocked-reason: two designs stand\n"), "{text}");
    assert!(
        text.ends_with(" question for the director replaced \u{2014} Flag, label, or both?\n"),
        "{text}"
    );
    let out = run(&["block", &id, "--director", "Flag, label, or both?"]);
    assert_eq!(out, format!("{id} already holds that question for the director; nothing changed\n"));

    // `--json` carries the question on both paths.
    let out = run(&["block", &id, "--director", "Which?", "--json"]);
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json["data"]["director_question"], "Which?");

    // Dropped, the task takes no question to the archive.
    run(&["drop", &id, "--reason", "superseded"]);
    assert!(!file_text(&repo, &id).contains("director-question:"));

    // `block` still wants one of the two.
    let other = add_task(&repo, "Another");
    meshwork(&repo).args(["block", &other]).assert().failure();
}

const WENT_UNANSWERED: &str = "the question held for the director went unanswered: Which rig?";

/// A task closed or dropped while it holds a question goes through, and
/// says so: a line of its own under the transition line, an entry of its
/// own in the log, and no reason left in the archive that names a question
/// the file no longer holds.
#[test]
fn close_says_an_open_director_question_went_unanswered() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());
    let held = |title: &str| {
        let verify = "exists docs/meshwork/config.toml";
        let id = add_id(&repo, &["add", title, "--verify", verify]);
        run(&["block", &id, "--director", "Which rig?"]);
        id
    };
    let cases: [(&str, &[&str], &str); 3] = [
        ("close", &[], "blocked\u{2192}done (verify exit 0)"),
        ("close", &["--waive", "moot"], "blocked\u{2192}done (waived: moot)"),
        ("drop", &["--reason", "superseded"], "blocked\u{2192}dropped"),
    ];
    for (verb, rest, line) in cases {
        let id = held(&format!("Held through {verb} {}", rest.len()));
        let out = run(&[&[verb, id.as_str()], rest].concat());
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], format!("{id} {line}"), "the transition line keeps its bytes:\n{out}");
        assert_eq!(lines[1], WENT_UNANSWERED, "{out}");

        let text = file_text(&repo, &id);
        assert!(!text.contains("director-question:"), "{text}");
        assert!(!text.contains("blocked-reason: a question for the director"), "{text}");
        let log: Vec<&str> = text.lines().rev().take(2).collect();
        assert!(
            log[1].ends_with(" question for the director went unanswered \u{2014} Which rig?"),
            "the entry before the transition:\n{text}"
        );
        assert!(log[0].contains(" blocked\u{2192}"), "the transition is the last entry:\n{text}");
    }
    let lint = run(&["lint"]);
    assert!(!lint.contains("director-gate-in-prose"), "{lint}");

    // A program reads the same from `--json`.
    for (verb, rest) in [("close", vec![]), ("drop", vec!["--reason", "superseded"])] {
        let id = held(&format!("Held through {verb} for a program"));
        let out = run(&[vec![verb, id.as_str(), "--json"], rest].concat());
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["data"]["director_question_unanswered"], "Which rig?", "{out}");
    }

    // A prose reason given beside the question stays, as any reason does.
    let id = add_id(&repo, &["add", "Both", "--verify", "exists docs/meshwork/config.toml"]);
    run(&["block", &id, "--reason", "two rigs stand", "--director", "Which rig?"]);
    assert!(run(&["close", &id]).contains(WENT_UNANSWERED));
    assert!(file_text(&repo, &id).contains("blocked-reason: two rigs stand\n"));

    // No question held, nothing said.
    let plain = add_id(&repo, &["add", "Plain", "--verify", "exists docs/meshwork/config.toml"]);
    run(&["block", &plain, "--reason", "waiting on a rig"]);
    let out = run(&["close", &plain]);
    assert!(!out.contains("unanswered"), "{out}");
    assert!(!file_text(&repo, &plain).contains("unanswered"));
}

/// The weather has a row for every blocked task, and a store with enough
/// of them filled the budget above the questions, which the truncation
/// then took with `next →`. The rows are what gives: the digest keeps a
/// few, says how many it left out and where they are, and the question
/// and the next task stand.
#[test]
fn prime_keeps_questions_under_a_long_weather() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let run = |args: &[&str]| on_day(&repo, "2026-08-02", Some(S1), args);
    let add = |title: &str| first_line(&run(&["add", title, "--verify", "true"]));
    let reason = "waiting on the vendor's reply about the firmware that the rig needs";
    for n in 0..46 {
        let id = add(&format!("Blocked task number {n} with a title of ordinary length"));
        run(&["block", &id, "--reason", reason]);
    }
    let held = add("Pick the batch surface");
    run(&["block", &held, "--director", "Flag or reserved label?"]);
    let next = add("Up next");

    let out = run(&["prime"]);
    assert!(out.len() <= 6 * 1024, "{} bytes:\n{out}", out.len());
    assert!(out.contains(PUT_TO_DIRECTOR), "{out}");
    assert!(out.contains(&format!("- {held} [0d] Flag or reserved label?")), "{out}");
    assert!(out.contains(&format!("next \u{2192} {next} Up next")), "{out}");
    assert!(!out.contains("truncated"), "{out}");
    let rows = out.lines().filter(|l| l.starts_with("- blocked ")).count();
    assert_eq!(rows, 6, "{out}");
    assert!(
        out.contains("- \u{2026} 41 more doing or blocked (6KB budget) \u{2014} `blocked` lists the blocked"),
        "{out}"
    );
}

/// A task whose whole work is the director's answer closes on the line
/// `reopen --answer` writes, by the pattern the skill gives for it: red
/// while the question is held, green once it is answered, and nothing for
/// lint to say of it. A reopen without an answer is refused, so it writes
/// no such line.
#[test]
fn verify_waits_on_the_director_answered_line() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".claude/skills/meshwork/references/verifies.md"),
    )
    .unwrap();
    let taught = "/^- 20[0-9]{2}-.* director answered$/";
    assert!(skill.contains(&format!("contains <task-file> {taught}")), "the skill gives the pattern");

    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_task(&repo, "Read back the five decisions");
    let run = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).assert().success());
    let file = task_file(&repo, &id);
    let file = file.strip_prefix(&repo).unwrap().to_str().unwrap();
    run(&["set", &id, "--verify", &format!("contains {file} {taught}")]);

    run(&["block", &id, "--director", "Do the five stand?"]);
    meshwork(&repo).args(["verify", &id]).assert().failure();
    let lint = stdout_of(&meshwork(&repo).arg("lint").assert());
    assert!(!lint.contains("verify-self-satisfying") && !lint.contains("director-gate"), "{lint}");

    // The hold has one way out, so the line is never written without an
    // answer quoted beside it.
    let refused = stderr_of(&meshwork(&repo).args(["reopen", &id]).assert().failure());
    assert!(refused.contains("--answer"), "{refused}");
    run(&["reopen", &id, "--answer", "They stand."]);
    let closed = run(&["close", &id]);
    assert!(closed.contains("verify exit 0"), "{closed}");
}
