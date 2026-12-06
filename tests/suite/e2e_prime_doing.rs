// `prime` names the work other sessions started and left — ahead of
// `next →`, worded as the instruction it is — and `next →` carries the
// last thing that happened to the task it names.

const LIST_DOING_SQL: &str = "SELECT id, claimed_by, title FROM tasks WHERE status = 'doing'";
const MAY_BE_RUNNING: &str = "a session may still be running these";

/// The line over the claims a day old or older: work that was left.
fn left_head(n: usize) -> String {
    format!(
        "started in other sessions 24h ago or more, still doing ({n}) \u{2014} \
         finish or release these first (reopen <id> releases):"
    )
}

/// The line over the claims under a day old: a session may hold them yet.
fn running_head(n: usize) -> String {
    format!(
        "started in other sessions under 24h ago, still doing ({n}) \u{2014} \
         {MAY_BE_RUNNING}: leave them unless the director hands you one:"
    )
}

/// `meshwork <args>` on `day`, as session `author` when one is given; stdout.
fn on_day(repo: &Path, day: &str, author: Option<&str>, args: &[&str]) -> String {
    let mut cmd = meshwork(repo);
    cmd.env("MESHWORK_TODAY", day).args(args);
    if let Some(author) = author {
        cmd.env("MESHWORK_AUTHOR", author);
    }
    stdout_of(&cmd.assert().success())
}

/// The index of the one line of `out` that is exactly `line`.
fn line_at(out: &str, line: &str) -> usize {
    out.lines()
        .position(|l| l == line)
        .unwrap_or_else(|| panic!("no line `{line}` in:\n{out}"))
}

#[test]
fn prime_lists_other_sessions_doing_before_next() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add = |title: &str, seq: &str| {
        let args = ["add", title, "--seq", seq, "--verify", "true"];
        first_line(&on_day(&repo, "2026-08-01", None, &args))
    };
    let left = add("Left by the first session", "10");
    let mine = add("Held by the second session", "20");
    let next = add("Up next", "30");

    // Nothing is doing: no block, and `next →` keeps its bytes with the
    // task's last log line on a line of its own beneath it.
    let out = on_day(&repo, "2026-08-02", Some(S2), &["prime"]);
    assert!(!out.contains("still doing"), "no doing task, no block:\n{out}");
    let at = line_at(&out, &format!("next \u{2192} {left} Left by the first session"));
    assert_eq!(out.lines().nth(at + 1), Some("  last log: 2026-08-01 created"), "{out}");

    on_day(&repo, "2026-08-01", Some(S1), &["start", &left]);
    on_day(&repo, "2026-08-03", Some(S2), &["start", &mine]);

    // The second session, three days after the first one's claim: that
    // task is named ahead of `next →` with who claimed it and how long
    // ago, and the task this session holds is not.
    let out = on_day(&repo, "2026-08-04", Some(S2), &["prime"]);
    let head = line_at(
        &out,
        &left_head(1),
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[head + 1], format!("- {left} [{S1}, 3d] Left by the first session"), "{out}");
    assert_eq!(lines[head + 2], format!("next \u{2192} {next} Up next"), "{out}");
    assert_eq!(lines[head + 3], "  last log: 2026-08-01 created", "{out}");

    // The first session sees the second's claim and not its own.
    let out = on_day(&repo, "2026-08-04", Some(S1), &["prime"]);
    let head = line_at(
        &out,
        &left_head(1),
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[head + 1], format!("- {mine} [{S2}, 1d] Held by the second session"), "{out}");
    assert!(lines[head + 2].starts_with("next \u{2192} "), "{out}");

    // No session author, no "this session": every claim is another's,
    // oldest first.
    let out = on_day(&repo, "2026-08-04", None, &["prime"]);
    let head = line_at(
        &out,
        &left_head(2),
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[head + 1], format!("- {left} [{S1}, 3d] Left by the first session"), "{out}");
    assert_eq!(lines[head + 2], format!("- {mine} [{S2}, 1d] Held by the second session"), "{out}");
    assert!(lines[head + 3].starts_with("next \u{2192} "), "{out}");

    // `--json` gains keys beside the ones it has.
    let js = on_day(&repo, "2026-08-04", Some(S2), &["prime", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(
        v["data"]["doing_in_other_sessions"],
        serde_json::json!([{
            "id": left, "title": "Left by the first session",
            "claimed_by": S1, "since": "2026-08-01", "age_days": 3,
            "age_hours": 72, "may_be_running": false,
        }]),
        "{v}"
    );
    assert_eq!(v["data"]["next"]["last_log"], "2026-08-01 created", "{v}");
    assert_eq!(v["data"]["next"]["id"], next.as_str(), "{v}");

    // Released: the claim goes with `reopen`, the block goes with the
    // claim, and the task leads `next →` saying what last happened to it.
    on_day(&repo, "2026-08-04", Some(S2), &["reopen", &left]);
    let out = on_day(&repo, "2026-08-04", Some(S2), &["prime"]);
    assert!(!out.contains("still doing"), "nothing left by another session:\n{out}");
    let at = line_at(&out, &format!("next \u{2192} {left} Left by the first session"));
    assert_eq!(
        out.lines().nth(at + 1),
        Some("  last log: 2026-08-04 doing\u{2192}open"),
        "{out}"
    );
}

/// A session the director runs beside this one does not outlive a day. A
/// claim younger than that is named under a line that says to leave it,
/// with its age in hours; at a day it is work that was left.
#[test]
fn prime_splits_other_sessions_doing_at_a_day() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add = |title: &str| {
        let args = ["add", title, "--verify", "true"];
        first_line(&on_day(&repo, "2026-08-01T09:00Z", None, &args))
    };
    let left = add("Left two days ago");
    let fresh = add("Claimed this morning");
    add("Up next");
    on_day(&repo, "2026-08-01T10:00Z", Some(S1), &["start", &left]);
    on_day(&repo, "2026-08-03T08:00Z", Some(S1), &["start", &fresh]);

    // Four hours after the second claim: it comes first, under the line
    // that says to leave it; the older one under the line that says to
    // take it; then `next →`.
    let out = on_day(&repo, "2026-08-03T12:00Z", Some(S2), &["prime"]);
    let head = line_at(&out, &running_head(1));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[head + 1], format!("- {fresh} [{S1}, 4h] Claimed this morning"), "{out}");
    assert_eq!(lines[head + 2], left_head(1), "{out}");
    assert_eq!(lines[head + 3], format!("- {left} [{S1}, 2d] Left two days ago"), "{out}");
    assert!(lines[head + 4].starts_with("next \u{2192} "), "{out}");

    // `--json` says which is which, oldest claim first.
    let js = on_day(&repo, "2026-08-03T12:00Z", Some(S2), &["prime", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    let rows = &v["data"]["doing_in_other_sessions"];
    assert_eq!(rows[0]["id"], left.as_str(), "{v}");
    assert_eq!(rows[0]["age_hours"], 50, "{v}");
    assert_eq!(rows[0]["may_be_running"], false, "{v}");
    assert_eq!(rows[1]["age_hours"], 4, "{v}");
    assert_eq!(rows[1]["may_be_running"], true, "{v}");

    // A minute short of a day, it is still the other session's.
    let out = on_day(&repo, "2026-08-04T07:59Z", Some(S2), &["prime"]);
    let head = line_at(&out, &running_head(1));
    let row = format!("- {fresh} [{S1}, 23h] Claimed this morning");
    assert_eq!(out.lines().nth(head + 1), Some(row.as_str()), "{out}");

    // At a day both are left work, and nothing says to leave anything.
    let out = on_day(&repo, "2026-08-04T08:00Z", Some(S2), &["prime"]);
    assert!(!out.contains(MAY_BE_RUNNING), "{out}");
    let head = line_at(&out, &left_head(2));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[head + 1], format!("- {left} [{S1}, 3d] Left two days ago"), "{out}");
    assert_eq!(lines[head + 2], format!("- {fresh} [{S1}, 1d] Claimed this morning"), "{out}");
}

/// The block is capped like also-ready: five rows, then a count and the
/// query that lists them — and under the byte budget it gives rows back.
#[test]
fn prime_lists_other_sessions_doing_before_next_capped() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let mut ids = Vec::new();
    for i in 0..7 {
        let title = format!("Left {i}");
        let id = first_line(&on_day(&repo, "2026-08-01", None, &["add", &title, "--verify", "true"]));
        // One a day, so the order of the rows is the order of the claims.
        on_day(&repo, &format!("2026-08-0{}", i + 1), Some(S1), &["start", &id]);
        ids.push(id);
    }
    let out = on_day(&repo, "2026-08-10", Some(S2), &["prime"]);
    let head = line_at(
        &out,
        &left_head(7),
    );
    let lines: Vec<&str> = out.lines().collect();
    for (i, id) in ids.iter().take(5).enumerate() {
        assert_eq!(lines[head + 1 + i], format!("- {id} [{S1}, {}d] Left {i}", 9 - i), "{out}");
    }
    assert_eq!(
        lines[head + 6],
        format!("\u{2026} and 2 more \u{2014} q \"{LIST_DOING_SQL}\""),
        "{out}"
    );
    assert!(!out.contains(&format!("- {} [", ids[5])), "the sixth is counted, not listed:\n{out}");
    // The query the line names runs, and returns every one of them.
    let rows = on_day(&repo, "2026-08-10", Some(S2), &["q", LIST_DOING_SQL]);
    for id in &ids {
        assert!(rows.contains(id.as_str()), "{rows}");
    }
    // `--json` is not capped.
    let js = on_day(&repo, "2026-08-10", Some(S2), &["prime", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["data"]["doing_in_other_sessions"].as_array().map(Vec::len), Some(7), "{v}");

    // Under the budget: blocked tasks fill the weather a line at a time
    // until something has to go. The block is then down to three rows,
    // still ahead of `next →`, and the digest is inside its bytes.
    let long = "a line long enough to reach the clamp and run past it ".repeat(4);
    on_day(&repo, "2026-08-01", None, &["add", "Ready", "--verify", "true"]);
    let mut squeezed = None;
    for i in 0..40 {
        let args = ["add", &format!("Blocked {i} {long}"), "--verify", "true"];
        let id = first_line(&on_day(&repo, "2026-08-01", None, &args));
        on_day(&repo, "2026-08-01", None, &["block", &id, "--reason", "waiting"]);
        let out = on_day(&repo, "2026-08-10", Some(S2), &["prime"]);
        assert!(out.len() <= 6144, "{} bytes", out.len());
        if out.contains("\u{2026} and 4 more") {
            squeezed = Some(out);
            break;
        }
        assert!(out.contains("\u{2026} and 2 more"), "whole until the budget bites:\n{out}");
    }
    let out = squeezed.expect("the budget took rows from the block before it cut the digest");
    let head = line_at(
        &out,
        &left_head(7),
    );
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[head + 3].starts_with(&format!("- {} [", ids[2])), "{out}");
    assert!(lines[head + 5].starts_with("next \u{2192} "), "{out}");
    assert_eq!(
        lines[head + 4],
        format!("\u{2026} and 4 more \u{2014} q \"{LIST_DOING_SQL}\""),
        "{out}"
    );
}
