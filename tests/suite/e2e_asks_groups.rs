// The asker's half of the loop: `asks` sorted by what each ask needs next,
// one named to take, and the answerer's own words under `answered-by` —
// read through the registry from the store the answer lives in.

/// An answering task in `repo`, filed and returned by id.
fn answer_in(repo: &Path, portfolio: &Path, ask_gid: &str) -> String {
    file_answer(repo, portfolio, ask_gid)
}

fn comment_as(repo: &Path, portfolio: &Path, id: &str, author: &str, text: &str) {
    meshwork(repo)
        .env("MESHWORK_PORTFOLIO", portfolio)
        .env("MESHWORK_TODAY", "2026-09-05T10:00Z")
        .args(["comment", id, text, "--as", author])
        .assert()
        .success();
}

/// Three asks out of beta, one in each state, and one ask in from alpha.
/// Returns (dir, portfolio, alpha, beta, the done answer's id, the live
/// answer's id).
fn asks_fixture() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
    String,
    String,
) {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    write_ask(&beta, "bz-0ld35t", "alpha", "2026-08-01");
    write_ask(&beta, "bz-m1ddle", "alpha", "2026-08-10");
    write_ask(&beta, "bz-n3w35t", "alpha", "2026-08-20");
    write_ask(&beta, "bz-un4n5w", "alpha", "2026-08-25");
    write_ask(&alpha, "az-1nb0und", "beta", "2026-08-28");

    // Two answered and done — the older ask answered second, so "oldest
    // answered" is about the ask and not about when its answer landed.
    let done_new = answer_in(&alpha, &portfolio, "beta#bz-m1ddle");
    comment_as(&alpha, &portfolio, &done_new, "claude (a1)", "Shipped in az-x; adopt by rerunning the gate.");
    at(&alpha, &portfolio, &["close", &done_new]);
    let done_old = answer_in(&alpha, &portfolio, "beta#bz-0ld35t");
    comment_as(&alpha, &portfolio, &done_old, "claude (a1)", "First note.");
    comment_as(
        &alpha,
        &portfolio,
        &done_old,
        "claude (a2)",
        "The door check moved to the hinge module.\nSecond line of the same comment.",
    );
    at(&alpha, &portfolio, &["close", &done_old]);
    // One being answered.
    let live = answer_in(&alpha, &portfolio, "beta#bz-n3w35t");
    (dir, portfolio, alpha, beta, done_old, live)
}

#[test]
fn asks_groups_by_state_and_names_next() {
    let (_dir, portfolio, alpha, beta, done_old, live) = asks_fixture();

    // The header and the rows are spelled as they always were; the counts
    // are a line of their own, and the states are the order of the rows.
    let out = at(&beta, &portfolio, &["asks"]);
    let (inbound, outbound) = out.split_once("asks out ").unwrap();
    assert_eq!(
        inbound,
        "asks in (1):\n\
         \x20 1 unanswered \u{b7} 0 being answered \u{b7} 0 answered and not yet closed there\n\
         \x20 alpha#az-1nb0und  Ask az-1nb0und of beta  (10d)\n"
    );
    let lines: Vec<&str> = outbound.lines().collect();
    assert_eq!(lines[0], "(4):");
    assert_eq!(
        lines[1],
        "  1 unanswered \u{b7} 1 being answered \u{b7} 2 answered and not yet closed here"
    );
    assert_eq!(lines[2], "  bz-un4n5w  \u{2192} alpha  Ask bz-un4n5w of alpha  (13d)");
    assert_eq!(
        lines[3],
        format!(
            "  bz-n3w35t  \u{2192} alpha  Ask bz-n3w35t of alpha  (18d)  answered-by alpha#{live} (open)"
        )
    );
    assert!(lines[4].starts_with("  bz-0ld35t  \u{2192} alpha  "), "{out}");
    assert!(lines[4].ends_with(&format!("answered-by alpha#{done_old} (done)")), "{out}");
    assert!(lines[6].starts_with("  bz-m1ddle  \u{2192} alpha  "), "{out}");
    // One ask named, the oldest answered, and worded as one thing to do.
    let next = lines.last().unwrap();
    assert!(next.starts_with("  next: bz-0ld35t \u{2014} "), "{out}");
    assert!(!next.contains("bz-m1ddle"), "{out}");
    assert_eq!(out.matches("next: ").count(), 1, "{out}");

    // The addressee sees the asks it answered as answered, until the asker
    // closes them; the capped surfaces still count only what is owed.
    let out = at(&alpha, &portfolio, &["asks"]);
    assert!(
        out.starts_with(
            "asks in (4):\n  1 unanswered \u{b7} 1 being answered \u{b7} 2 answered and not yet closed there\n"
        ),
        "{out}"
    );
    assert!(!out.contains("next: "), "no ask of alpha's own is answered:\n{out}");
    let ready = at(&alpha, &portfolio, &["ready"]);
    assert!(ready.contains("addressed to this repo (2):"), "{ready}");

    // `--json` carries the group on every row, both directions.
    let v: serde_json::Value =
        serde_json::from_str(&at(&beta, &portfolio, &["asks", "--json"])).unwrap();
    let groups = |dir: &str| -> Vec<(String, String)> {
        v["data"][dir]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["id"].as_str().or(r["gid"].as_str()).unwrap().to_string(),
                    r["group"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    };
    assert_eq!(
        groups("out"),
        [
            ("bz-un4n5w", "unanswered"),
            ("bz-n3w35t", "being-answered"),
            ("bz-0ld35t", "answered"),
            ("bz-m1ddle", "answered"),
        ]
        .map(|(a, b)| (a.to_string(), b.to_string()))
    );
    assert_eq!(
        groups("in"),
        [("alpha#az-1nb0und".to_string(), "unanswered".to_string())]
    );
    assert_eq!(v["data"]["next"], "bz-0ld35t", "{v}");

    // Nothing answered: nothing named.
    let (dir, portfolio) = portfolio_fixture();
    let beta = dir.path().join("beta");
    write_ask(&beta, "bz-0nly1", "alpha", "2026-08-01");
    let out = at(&beta, &portfolio, &["asks"]);
    assert!(!out.contains("next: "), "{out}");
    let v: serde_json::Value =
        serde_json::from_str(&at(&beta, &portfolio, &["asks", "--json"])).unwrap();
    assert!(v["data"]["next"].is_null(), "{v}");
}

#[test]
fn show_ask_prints_the_answer() {
    let (_dir, portfolio, alpha, beta, done_old, live) = asks_fixture();

    // `show` on the ask: the answering task's last comment, whole, under
    // the line that names it.
    let out = at(&beta, &portfolio, &["show", "bz-0ld35t"]);
    assert!(
        out.contains(&format!(
            "ask: \u{2192} alpha (37d) \u{b7} answered-by alpha#{done_old} (done)\n\
             \x20 | 2026-09-05T10:00Z [claude (a2)]\n\
             \x20 | The door check moved to the hinge module.\n\
             \x20 | Second line of the same comment.\n"
        )),
        "{out}"
    );
    assert!(!out.contains("First note."), "the last comment only:\n{out}");

    // `asks` carries one line of it under the row, newlines folded.
    let out = at(&beta, &portfolio, &["asks"]);
    assert!(
        out.contains(&format!(
            "answered-by alpha#{done_old} (done)\n\
             \x20     | 2026-09-05T10:00Z [claude (a2)] The door check moved to the hinge module. \
             Second line of the same comment.\n"
        )),
        "{out}"
    );

    // A live answer with no comment speaks through its handoff.
    std::fs::write(alpha.join("note.md"), "Half done: the frame is in, the hinge is not.\n").unwrap();
    at(&alpha, &portfolio, &["set", &live, "--handoff", "@note.md"]);
    let out = at(&beta, &portfolio, &["show", "bz-n3w35t"]);
    assert!(
        out.contains(&format!(
            "answered-by alpha#{live} (open)\n\
             \x20 | handoff\n\
             \x20 | Half done: the frame is in, the hinge is not.\n"
        )),
        "{out}"
    );

    // An answering task that says nothing: the line says so.
    write_ask(&beta, "bz-s1lent", "alpha", "2026-08-26");
    let silent = answer_in(&alpha, &portfolio, "beta#bz-s1lent");
    let out = at(&beta, &portfolio, &["show", "bz-s1lent"]);
    assert!(
        out.contains(&format!(
            "answered-by alpha#{silent} (open)\n\x20 | (the answering task carries no comment or handoff)\n"
        )),
        "{out}"
    );

    // `--json` carries the text on both verbs, whole.
    let v: serde_json::Value =
        serde_json::from_str(&at(&beta, &portfolio, &["show", "bz-0ld35t", "--json"])).unwrap();
    assert_eq!(
        v["data"]["answered_by"]["said"],
        serde_json::json!({
            "from": "comment", "date": "2026-09-05T10:00Z", "author": "claude (a2)",
            "text": "The door check moved to the hinge module.\nSecond line of the same comment.",
        }),
        "{v}"
    );
    let v: serde_json::Value =
        serde_json::from_str(&at(&beta, &portfolio, &["asks", "--json"])).unwrap();
    let row = v["data"]["out"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "bz-n3w35t")
        .unwrap();
    assert_eq!(row["answered_by"]["said"]["from"], "handoff", "{v}");
    assert_eq!(
        row["answered_by"]["said"]["text"],
        "Half done: the frame is in, the hinge is not.",
        "{v}"
    );

    // What they wrote is foreign text: controls are stripped on the way to
    // the terminal, and a long comment is cut at the excerpt cap.
    let file = task_file(&alpha, &done_old);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        format!("{text}- 2026-09-06T10:00Z [mallory] \u{1b}[2Jwiped {}\n", "x".repeat(6000)),
    )
    .unwrap();
    let out = at(&beta, &portfolio, &["show", "bz-0ld35t"]);
    assert!(!out.contains('\u{1b}'), "escape reached the terminal");
    assert!(out.contains("  | [2Jwiped xxxx"), "{out}");
    assert!(out.contains("more bytes on alpha#"), "{out}");
    assert!(!out.contains(&"x".repeat(4200)), "uncapped");
}
