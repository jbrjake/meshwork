// e2e part-file: the landing checklist the session-boundary hook appends
// when it fires: what a session that stops here would leave behind. Store
// paths git calls uncommitted, tasks the session still holds in `doing`,
// and the next ready task with whether it carries a handoff. A line prints
// only when it has something to say, and what the hook cannot read it
// leaves out. include!d from e2e.rs so test paths stay flat
// (`e2e::plugin_hook_landing_checklist_names_what_is_left`); the hook's
// harness is e2e_plugin_boundary.rs's.

/// The project's shim as a script over the test binary, so the hook asks
/// the store through the path every adopter's hook does.
fn checklist_shim(repo: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let shim = repo.join("docs/meshwork/meshwork");
    std::fs::write(&shim, script).unwrap();
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn checklist_working_shim(repo: &Path) {
    let script = format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", env!("CARGO_BIN_EXE_meshwork"));
    checklist_shim(repo, &script);
}

/// A verb run the way a session's shim runs it: under the session's author.
fn checklist_as(repo: &Path, session: &str, args: &[&str]) {
    meshwork(repo)
        .env("MESHWORK_AUTHOR", format!("claude ({session})"))
        .args(args)
        .assert()
        .success();
}

/// What the hook appends to its sentence after a close past the line.
fn checklist_lines(repo: &Path, transcript: &Path) -> Vec<String> {
    let close = "docs/meshwork/meshwork close az-k7f3";
    let input = boundary_input("PostToolUse", close, transcript).to_string();
    let said = boundary_says(repo, "close", &input).expect("past the line the hook speaks");
    let text = said["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    let mut lines = text.lines().map(str::to_string);
    assert_eq!(lines.next(), Some(boundary_sentence(760)), "the sentence leads:\n{text}");
    lines.collect()
}

/// After the sentence, one line for each thing the landing still owes: the
/// store's uncommitted paths, the tasks this session claimed and left in
/// `doing`, the next ready task and whether a handoff waits on it. Another
/// session's claim is not this session's to land.
#[test]
fn plugin_hook_landing_checklist_names_what_is_left() {
    let (dir, repo) = fixture_repo("alpha");
    checklist_working_shim(&repo);
    boundary_commit(&repo, "the store as the session found it");
    let past = boundary_transcript(dir.path(), 760_400);
    assert_eq!(
        checklist_lines(&repo, &past),
        ["- next ready is az-n33d, which carries a handoff"],
        "a clean store and nothing claimed"
    );

    checklist_as(&repo, BOUNDARY_SESSION, &["start", "az-n33d"]);
    std::fs::write(repo.join("scratch-notes.txt"), "not the store's\n").unwrap();
    assert_eq!(
        checklist_lines(&repo, &past),
        [
            "- 1 path under docs/meshwork is uncommitted",
            "- this session still holds in doing: az-n33d",
            "- next ready is az-r3l8, which carries no handoff",
        ],
        "the session started a task and left it; a file outside the store is not counted"
    );

    // The session id is text in the query the hook puts to the store: one
    // written to match every claim matches none.
    let mut hostile = boundary_input("PostToolUse", "docs/meshwork/meshwork close az-k7f3", &past);
    hostile["session_id"] = "x' OR 'a)'='a".into();
    let said = boundary_says(&repo, "close", &hostile.to_string()).unwrap();
    let text = said["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    assert!(
        !text.contains("holds in doing") && text.contains("- next ready is az-r3l8"),
        "a session id is never query syntax:\n{text}"
    );

    checklist_as(&repo, "another-session", &["start", "az-r3l8"]);
    assert_eq!(
        checklist_lines(&repo, &past),
        [
            "- 2 paths under docs/meshwork are uncommitted",
            "- this session still holds in doing: az-n33d",
            "- next ready is az-q2r4, which carries no handoff",
        ],
        "another session's claim moves the queue and is not this one's to land"
    );

    boundary_commit(&repo, "the session commits its store");
    assert_eq!(
        checklist_lines(&repo, &past),
        [
            "- this session still holds in doing: az-n33d",
            "- next ready is az-q2r4, which carries no handoff",
        ],
        "a committed store drops its line"
    );
}

/// A refused start carries the same lines, after the way past the refusal.
#[test]
fn plugin_hook_landing_checklist_follows_a_refused_start() {
    let (dir, repo) = fixture_repo("alpha");
    checklist_working_shim(&repo);
    boundary_commit(&repo, "the store as the session found it");
    let past = boundary_transcript(dir.path(), 760_400);
    checklist_as(&repo, BOUNDARY_SESSION, &["start", "az-n33d"]);

    let start = "docs/meshwork/meshwork start az-r3l8";
    let input = boundary_input("PreToolUse", start, &past).to_string();
    let said = boundary_says(&repo, "start", &input).expect("past the line the start is refused");
    assert_eq!(said["hookSpecificOutput"]["permissionDecision"], "deny");
    assert_eq!(
        said["hookSpecificOutput"]["permissionDecisionReason"],
        format!(
            "{} To start az-r3l8 anyway, say why and run the same start again.\n\
             - 1 path under docs/meshwork is uncommitted\n\
             - this session still holds in doing: az-n33d\n\
             - next ready is az-r3l8, which carries no handoff",
            boundary_sentence(760)
        )
    );
}

/// Each line stands on what the hook could read. Nothing ready: no next
/// line. A shim that cannot answer: git's line alone. No git either: the
/// sentence alone, as in a project with no store at all.
#[test]
fn plugin_hook_landing_checklist_prints_only_what_it_knows() {
    let (dir, repo) = git_repo("solo");
    init_store(&repo);
    checklist_working_shim(&repo);
    let report = ["add", "Write the report", "--verify", "exists REPORT.md", "--docs", "README.md"];
    let notes = ["add", "Write the notes", "--verify", "exists NOTES.md", "--docs", "README.md"];
    let (report, notes) = (add_id(&repo, &report), add_id(&repo, &notes));
    let mut ids = [report.as_str(), notes.as_str()];
    ids.sort_unstable();
    boundary_commit(&repo, "two tasks");
    let past = boundary_transcript(dir.path(), 760_400);

    for id in ids {
        checklist_as(&repo, BOUNDARY_SESSION, &["start", id]);
    }
    assert_eq!(
        checklist_lines(&repo, &past),
        [
            "- 2 paths under docs/meshwork are uncommitted".to_string(),
            format!("- this session still holds in doing: {}, {}", ids[0], ids[1]),
        ],
        "every task is claimed, so nothing is next"
    );

    std::fs::write(repo.join("REPORT.md"), "the report\n").unwrap();
    checklist_as(&repo, BOUNDARY_SESSION, &["close", &report]);
    assert_eq!(
        checklist_lines(&repo, &past),
        [
            "- 3 paths under docs/meshwork are uncommitted".to_string(),
            format!("- this session still holds in doing: {notes}"),
        ],
        "a task the session closed is no longer held; its move to the archive is uncommitted"
    );

    checklist_as(&repo, BOUNDARY_SESSION, &["block", &notes, "--reason", "waiting on a part"]);
    assert_eq!(
        checklist_lines(&repo, &past),
        ["- 3 paths under docs/meshwork are uncommitted"],
        "a blocked task keeps its claim and is not in doing"
    );

    boundary_commit(&repo, "the store, committed");
    checklist_shim(&repo, BOUNDARY_LINE_ONLY_SHIM);
    assert_eq!(
        checklist_lines(&repo, &past),
        ["- 1 path under docs/meshwork is uncommitted"],
        "a shim that cannot answer for the queue leaves git's line alone"
    );

    std::fs::remove_dir_all(repo.join(".git")).unwrap();
    assert_eq!(
        checklist_lines(&repo, &past),
        Vec::<String>::new(),
        "with no git to ask either, the sentence stands alone"
    );
}
