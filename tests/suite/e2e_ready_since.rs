// e2e part-file: `ready_since` — when a ready task last became ready — on
// the `attention` view and as an age on `ready`'s rows, and the lint code
// for a task that sat ready past the triage age while later work was
// started. Every stamp is pinned with `MESHWORK_TODAY`. Included by e2e.rs.

/// A store walked through one September: a task ready from its filing,
/// one released by the task it needed, an umbrella released by its child,
/// one released from `blocked`, and one still waiting. Returns the repo
/// and the five ids in that order.
fn september_store() -> (tempfile::TempDir, std::path::PathBuf, [String; 5]) {
    let (guard, repo) = git_repo("work");
    init_store(&repo);
    let add = |day: &str, args: &[&str]| add_on(&repo, day, args);
    let filed = "2026-09-01T08:00Z";
    let plain = add(filed, &["add", "Ready from the start", "--verify", "true"]);
    let needed = add(filed, &["add", "Needed first", "--verify", "true"]);
    let released = add(
        filed,
        &["add", "Waits on one task", "--verify", "true", "--needs", &needed],
    );
    let umbrella = add(filed, &["add", "Umbrella", "--verify", "true"]);
    let child = add(
        filed,
        &["add", "Child", "--verify", "true", "--parent", &umbrella],
    );
    let held = add(filed, &["add", "Blocked, then released", "--verify", "true"]);
    let waiting = add(filed, &["add", "Still waiting", "--verify", "true"]);
    let never = add(filed, &["add", "Never closes", "--verify", "true"]);
    on_day(&repo, filed, None, &["dep", "add", &waiting, "--needs", &never]);

    on_day(&repo, "2026-09-03T10:00Z", None, &["block", &held, "--reason", "no part"]);
    on_day(&repo, "2026-09-05T09:30Z", None, &["close", &needed]);
    on_day(&repo, "2026-09-07T16:45Z", None, &["close", &child]);
    on_day(&repo, "2026-09-09T11:15Z", None, &["reopen", &held]);
    (guard, repo, [plain, released, umbrella, held, waiting])
}

/// `ready_since` is the moment the ready predicate last became true: the
/// latest of the task's filing, its own last return to `open`, its last
/// `needs:` target going terminal and its last child going terminal. The
/// view carries it for ready tasks and NULL for the rest; `ready` prints
/// it as an age from one day up, and `--json` carries the stamp.
#[test]
fn ready_since_column() {
    let (_g, repo, [plain, released, umbrella, held, waiting]) = september_store();
    let now = "2026-09-20T12:00Z";

    let view = on_day(
        &repo,
        now,
        None,
        &["q", "SELECT id, ready_since FROM attention ORDER BY id", "--json"],
    );
    let v: serde_json::Value = serde_json::from_str(&view).unwrap();
    let since = |id: &str| {
        v["data"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r[0] == id)
            .unwrap_or_else(|| panic!("{id} is live and has a row: {v}"))[1]
            .clone()
    };
    assert_eq!(since(&plain), "2026-09-01T08:00:00", "its filing");
    assert_eq!(since(&released), "2026-09-05T09:30:00", "the task it needed closed");
    assert_eq!(since(&umbrella), "2026-09-07T16:45:00", "its last child closed");
    assert_eq!(since(&held), "2026-09-09T11:15:00", "its own return to open");
    assert!(since(&waiting).is_null(), "not ready: no moment to name: {v}");

    let out = on_day(&repo, now, None, &["ready"]);
    let row = |id: &str| {
        out.lines()
            .find(|l| l.starts_with(id))
            .unwrap_or_else(|| panic!("{id} is ready:\n{out}"))
            .to_string()
    };
    assert_eq!(row(&plain), format!("{plain}  Ready from the start  (ready 19d)"));
    assert_eq!(row(&released), format!("{released}  Waits on one task  (ready 15d)"));
    assert_eq!(row(&umbrella), format!("{umbrella}  Umbrella  (ready 12d)"));
    assert_eq!(row(&held), format!("{held}  Blocked, then released  (ready 11d)"));
    assert!(!out.contains(&waiting), "{out}");

    // Under a day the row is the row it always was.
    let fresh = add_on(&repo, now, &["add", "Filed a moment ago", "--verify", "true"]);
    let out = on_day(&repo, "2026-09-21T11:59Z", None, &["ready"]);
    assert!(
        out.lines().any(|l| l == format!("{fresh}  Filed a moment ago")),
        "{out}"
    );

    let v: serde_json::Value =
        serde_json::from_str(&on_day(&repo, now, None, &["ready", "--json"])).unwrap();
    let json_row = |id: &str| {
        v["data"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("{id}: {v}"))
            .clone()
    };
    assert_eq!(json_row(&released)["ready_since"], "2026-09-05T09:30Z", "{v}");
    assert_eq!(json_row(&released)["ready_days"], 15, "{v}");
    assert_eq!(json_row(&fresh)["ready_days"], 0, "{v}");
}

/// The `ready-stale` finding of one task, as `lint --json` carries it.
fn ready_stale(repo: &Path, now: &str, id: &str) -> Option<String> {
    let out = on_day(repo, now, None, &["lint", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    v["data"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["code"] == "ready-stale" && f["subject"] == id)
        .map(|f| f["message"].as_str().unwrap().to_string())
}

/// A task ready longer than the triage age is a finding once work filed
/// after it became ready has been started — never before, never for an
/// ask, and the age is `[decay] triage_days`.
#[test]
fn lint_ready_stale() {
    let (_g, repo, [plain, released, _, held, waiting]) = september_store();
    let ask = add_on(
        &repo,
        "2026-09-01T08:00Z",
        &["add", "Ask a sibling", "--verify", "true", "--to", "elsewhere"],
    );

    // Past the age with nothing started since: old, not passed over.
    assert_eq!(ready_stale(&repo, "2026-09-20T12:00Z", &plain), None);

    // Work filed later is taken — one task started, one closed without a
    // start, one dropped, which is not taking it. The tasks that were
    // ready before those were filed have been passed over.
    let later = add_on(
        &repo,
        "2026-09-06T09:00Z",
        &["add", "Filed later, started first", "--verify", "true"],
    );
    let direct = add_on(
        &repo,
        "2026-09-06T09:05Z",
        &["add", "Filed later, closed outright", "--verify", "true"],
    );
    let dropped = add_on(
        &repo,
        "2026-09-06T09:10Z",
        &["add", "Filed later, dropped", "--verify", "true"],
    );
    assert_eq!(ready_stale(&repo, "2026-09-20T12:00Z", &plain), None, "filed, not taken");
    on_day(&repo, "2026-09-20T13:00Z", None, &["start", &later]);
    on_day(&repo, "2026-09-20T13:05Z", None, &["close", &direct]);
    on_day(&repo, "2026-09-20T13:10Z", None, &["drop", &dropped]);
    let now = "2026-09-21T12:00Z";
    assert_eq!(
        ready_stale(&repo, now, &plain).as_deref(),
        Some(
            "ready since 2026-09-01 (20d, past the 14d triage age) while 2 task(s) filed since \
             were started or closed \u{2014} take it, re-rank it or drop it"
        )
    );
    assert!(
        ready_stale(&repo, now, &released).is_some(),
        "ready since the 5th, before the later task was filed"
    );
    for (id, why) in [
        (&held, "ready since the 9th: the later task was filed before that"),
        (&waiting, "not ready"),
        (&later, "doing"),
        (&ask, "an ask waits on another repo, not on this queue"),
    ] {
        assert_eq!(ready_stale(&repo, now, id), None, "{why}");
    }

    // The text report folds the rows into one line — these two and the
    // task the waiting one needs — and --explain lists them under what
    // the finding judges and cannot know.
    let out = on_day(&repo, now, None, &["lint"]);
    assert!(
        out.lines().any(|l| l
            == "3 tasks ready past the triage age while later work was taken \u{2014} \
                lint --explain ready-stale"),
        "{out}"
    );
    assert!(!out.contains("warning[ready-stale]"), "{out}");
    let out = on_day(&repo, now, None, &["lint", "--explain", "ready-stale"]);
    assert!(out.starts_with("ready-stale: a ready task"), "{out}");
    assert!(out.contains("parked on purpose"), "{out}");
    assert!(out.contains(&format!("warning[ready-stale] {plain}: ready since 2026-09-01")), "{out}");

    // Inside the age nothing is said, and the age is the store's to set.
    assert_eq!(ready_stale(&repo, "2026-09-10T12:00Z", &plain), None, "9 days");
    let config = repo.join("docs/meshwork/config.toml");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("\n[decay]\ntriage_days = 30\n");
    std::fs::write(&config, text).unwrap();
    assert_eq!(ready_stale(&repo, now, &plain), None, "20 days of 30");
    let message = ready_stale(&repo, "2026-10-05T12:00Z", &plain).expect("34 days of 30");
    assert!(message.contains("(34d, past the 30d triage age)"), "{message}");
}
