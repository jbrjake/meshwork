// e2e part-file: lint scoped to what was asked — one task by id, or the
// tasks the session wrote to. A scope narrows the rows and the repairs;
// the count under them is always the whole store's. Included by e2e.rs.

/// The `cat >>` damage `lint --fix` mends: a line below the tail sections.
fn strand_a_line(repo: &Path, id: &str) -> std::path::PathBuf {
    let path = task_file(repo, id);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("Prose appended below the tail by cat >>.\n");
    std::fs::write(&path, text).unwrap();
    path
}

/// The whole store's warning count, as unscoped `lint --json` gives it.
fn store_warnings(repo: &Path) -> u64 {
    let out = stdout_of(&meshwork(repo).args(["lint", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    v["data"]["warnings"].as_u64().unwrap()
}

/// The finding rows of a text report.
fn finding_rows(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("warning[") || l.starts_with("error["))
        .collect()
}

/// A store with the same mendable damage in two tasks, and an archive at
/// the bundling threshold: the repo, the task a scope will name, the other.
fn twice_damaged_store() -> (tempfile::TempDir, std::path::PathBuf, String, String) {
    let (guard, repo) = git_repo("work");
    init_store(&repo);
    let mine = add_task(&repo, "The one to mend");
    let other = add_task(&repo, "Damaged the same way");
    strand_a_line(&repo, &mine);
    strand_a_line(&repo, &other);
    let archive = repo.join("docs/meshwork/archive");
    std::fs::create_dir_all(&archive).unwrap();
    for n in 1..=100 {
        let id = format!("wo-c{n:04}");
        std::fs::write(
            archive.join(format!("{id}-closed-thing-{n}.md")),
            format!(
                "---\nid: {id}\ntitle: Closed thing {n}\nstatus: done\n\
                 verify: exists docs/meshwork/config.toml\n---\n\n\
                 ## log\n- 2026-08-01 created\n- 2026-08-02 open\u{2192}done\n"
            ),
        )
        .unwrap();
    }
    (guard, repo, mine, other)
}

/// The line a one-task report ends on: its rows, over the store's count.
fn task_tail(repo: &Path, id: &str, rows: usize) -> String {
    format!(
        "{rows} finding(s) for {id} \u{2014} 0 error(s), {} warning(s) in all",
        store_warnings(repo)
    )
}

/// `lint --fix <id>` mends that task's file and nothing else: another file
/// with the same damage keeps its bytes, the archive is not bundled, and
/// both are named as left. The rows are that task's, over the store's
/// count; the id alone is the same report with nothing written.
#[test]
fn lint_fix_scoped_to_one_id() {
    let (_g, repo, mine, other) = twice_damaged_store();
    let (mine_path, other_path) = (task_file(&repo, &mine), task_file(&repo, &other));
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    let (mine_damaged, other_damaged) = (read(&mine_path), read(&other_path));
    let bundle = repo.join("docs/meshwork/archive/bundle-0001.md");

    // The id alone reads one task's findings and writes nothing.
    let out = stdout_of(&meshwork(&repo).args(["lint", &mine]).assert().success());
    let rows = finding_rows(&out);
    assert!(rows.iter().any(|l| l.contains("stray-tail-content")), "{out}");
    assert!(rows.iter().all(|l| l.contains(&mine)), "only its rows:\n{out}");
    assert!(
        rows.iter().any(|l| l.contains("verify-shell")),
        "a scope is short enough that nothing folds:\n{out}"
    );
    assert_eq!(out.lines().last().unwrap(), task_tail(&repo, &mine, rows.len()));
    assert_eq!(read(&mine_path), mine_damaged, "a read repairs nothing");

    let out = stdout_of(&meshwork(&repo).args(["lint", "--fix", &mine]).assert().success());
    assert!(out.contains("fixed 1 file(s)"), "{out}");
    assert!(
        read(&mine_path).contains("lint --fix: relocated 1 stray line"),
        "the task named is mended:\n{}",
        read(&mine_path)
    );
    assert_eq!(read(&other_path), other_damaged, "another task's file keeps its bytes");
    assert!(!bundle.exists(), "one task's repair never bundles the archive");
    let left = out
        .lines()
        .find(|l| l.starts_with("left unrepaired elsewhere"))
        .unwrap_or_else(|| panic!("what was left is said:\n{out}"));
    assert!(left.contains(&other) && !left.contains(&mine), "{left}");
    assert!(left.contains("the archive (100 loose files)"), "{left}");
    assert!(left.contains("`lint --fix`"), "and what mends it: {left}");
    let rows = finding_rows(&out);
    assert!(!rows.is_empty() && rows.iter().all(|l| l.contains(&mine)), "{out}");
    assert!(!out.contains("stray-tail-content"), "its finding cleared:\n{out}");
    assert_eq!(out.lines().last().unwrap(), task_tail(&repo, &mine, rows.len()));

    // An id the store does not hold is refused before anything is mended.
    let err = stderr_of(
        &meshwork(&repo)
            .args(["lint", "--fix", "wo-nope"])
            .assert()
            .failure(),
    );
    assert!(err.contains("wo-nope not found"), "{err}");
    assert_eq!(read(&other_path), other_damaged);
}

/// The same scoped repair under `--json` names its scope and what it left;
/// bare `lint --fix` then repairs everything, as it always has; and an
/// error outside a scope still fails the call, which says where it is.
#[test]
fn lint_fix_scoped_to_one_id_leaves_the_store_to_bare_fix() {
    let (_g, repo, mine, other) = twice_damaged_store();
    let other_path = task_file(&repo, &other);
    let bundle = repo.join("docs/meshwork/archive/bundle-0001.md");

    let out = stdout_of(
        &meshwork(&repo)
            .args(["lint", "--fix", &mine, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["data"]["scope"]["tasks"], serde_json::json!([mine]), "{v}");
    let left: Vec<&str> = v["data"]["left"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap())
        .collect();
    assert_eq!(left, [other.as_str(), "the archive (100 loose files)"], "{v}");
    assert_eq!(v["data"]["warnings"], store_warnings(&repo), "{v}");
    let findings = v["data"]["findings"].as_array().unwrap();
    assert!(
        !findings.is_empty() && findings.iter().all(|f| f["subject"] == mine.as_str()),
        "{v}"
    );

    // Bare --fix: every repair, the archive too, and nothing left to name.
    let out = stdout_of(&meshwork(&repo).args(["lint", "--fix"]).assert().success());
    assert!(out.contains("fixed 1 file(s)"), "{out}");
    assert!(std::fs::read_to_string(&other_path)
        .unwrap()
        .contains("lint --fix: relocated 1 stray line"));
    assert!(bundle.is_file(), "{out}");
    assert!(!out.contains("left unrepaired"), "{out}");
    assert_eq!(
        out.lines().last().unwrap(),
        format!("0 error(s), {} warning(s)", store_warnings(&repo))
    );

    // An error outside the scope still fails the call, and the failure
    // says where the error is. The store's own repair is not one task's.
    let attributes = repo.join("docs/meshwork/.gitattributes");
    std::fs::remove_file(&attributes).unwrap();
    let run = meshwork(&repo).args(["lint", "--fix", &mine]).assert().failure();
    let (out, err) = (stdout_of(&run), stderr_of(&run));
    assert!(finding_rows(&out).iter().all(|l| l.contains(&mine)), "{out}");
    assert!(
        out.contains("left unrepaired elsewhere") && out.contains("docs/meshwork/.gitattributes"),
        "{out}"
    );
    assert!(!attributes.exists(), "{out}");
    assert!(
        err.contains("lint error(s), 1 outside what was asked \u{2014} `lint` lists them"),
        "{err}"
    );
}

/// The line a session's report ends on: its rows, over the store's count.
fn session_tail(repo: &Path, touched: usize, rows: usize) -> String {
    format!(
        "{rows} finding(s) for the {touched} task(s) this session touched \u{2014} \
         0 error(s), {} warning(s) in all",
        store_warnings(repo)
    )
}

/// `lint --session` is the report for the tasks the session author wrote
/// to, and for a finding elsewhere that names one of them. Another
/// session's work is not in it, and the count under the rows is the store's.
#[test]
fn lint_scoped_to_session_touched() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let standing = add_id(&repo, &["add", "Standing", "--verify", "true", "--seq", "10"]);
    let quiet = add_task(&repo, "Nobody's this session");
    let edited = add_task(&repo, "Edited by the session");

    // Without a session author there is no session to scope to.
    let err = stderr_of(&meshwork(&repo).args(["lint", "--session"]).assert().failure());
    assert!(err.contains("MESHWORK_AUTHOR"), "{err}");

    // A session that has written nothing: no rows, the store's count.
    let out = as_session(&repo, S1, &["lint", "--session"]);
    assert_eq!(out, format!("{}\n", session_tail(&repo, 0, 0)));

    // It files one task onto a taken seq and sets a field on another.
    let filed = first_line(&as_session(
        &repo,
        S1,
        &["add", "Filed here", "--verify", "true", "--seq", "10"],
    ));
    as_session(&repo, S1, &["set", &edited, "--seq", "20"]);
    let out = as_session(&repo, S1, &["lint", "--session"]);
    let rows = finding_rows(&out);
    assert!(
        rows.iter().all(|l| l.contains(&filed) || l.contains(&edited)),
        "every row is about a task the session wrote to:\n{out}"
    );
    let collision = rows
        .iter()
        .find(|l| l.contains("seq-collision"))
        .unwrap_or_else(|| panic!("the collision the session's add made:\n{out}"));
    assert!(collision.contains(&standing) && collision.contains(&filed), "{collision}");
    assert!(
        rows.iter().any(|l| l.contains("verify-trivial") && l.contains(&edited)),
        "a task `set` changed is one it touched:\n{out}"
    );
    assert!(
        rows.iter().any(|l| l.contains("verify-shell") && l.contains(&filed)),
        "nothing folds under a scope:\n{out}"
    );
    assert!(!out.contains(&quiet) && !out.contains("lint --explain"), "{out}");
    assert_eq!(out.lines().last().unwrap(), session_tail(&repo, 2, rows.len()));

    // --json: the scope's tasks in the order first written, its findings,
    // the store's counts.
    let v: serde_json::Value =
        serde_json::from_str(&as_session(&repo, S1, &["lint", "--session", "--json"])).unwrap();
    assert_eq!(v["data"]["scope"]["tasks"], serde_json::json!([filed, edited]), "{v}");
    assert_eq!(v["data"]["findings"].as_array().unwrap().len(), rows.len(), "{v}");
    assert_eq!(v["data"]["warnings"], store_warnings(&repo), "{v}");

    // Another session sees none of that; a scope is one or the other.
    assert_eq!(
        as_session(&repo, S2, &["lint", "--session"]),
        format!("{}\n", session_tail(&repo, 0, 0))
    );
    let err = stderr_of(
        &meshwork(&repo)
            .env("MESHWORK_AUTHOR", S1)
            .args(["lint", "--session", &edited])
            .assert()
            .failure(),
    );
    assert!(err.contains("cannot be used with"), "{err}");
}

/// A close makes another task's handoff stale. The finding sits on that
/// task and names the one this session closed, so it is in the report: the
/// row a session caused is rarely on the task it wrote to.
#[test]
fn lint_scoped_to_session_touched_carries_what_it_caused_elsewhere() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let cited = add_task(&repo, "Cited, then closed");
    let holder = add_task(&repo, "Carries a handoff");
    add_task(&repo, "Nothing to do with either");
    meshwork(&repo)
        .args(["set", &holder, "--handoff", &format!("Pick this up after {cited}.")])
        .assert()
        .success();

    as_session(&repo, S1, &["close", &cited]);
    let out = as_session(&repo, S1, &["lint", "--session"]);
    let rows = finding_rows(&out);
    assert!(
        rows.iter().any(|l| {
            l.starts_with(&format!("warning[handoff-cites-closed] {holder}: ")) && l.contains(&cited)
        }),
        "a finding its close caused on a task it never wrote to:\n{out}"
    );
    assert!(rows.iter().all(|l| l.contains(&cited)), "{out}");
    assert_eq!(out.lines().last().unwrap(), session_tail(&repo, 1, rows.len()));
}

/// Every verb that writes a task's file puts the task in the session's
/// scope — one fresh task and one fresh session each — and a verb that
/// only reads puts nothing there.
#[test]
fn lint_scoped_to_session_touched_by_every_writing_verb() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let needed = add_task(&repo, "Needed by others");
    std::fs::write(repo.join("note.txt"), "evidence\n").unwrap();
    std::fs::create_dir_all(repo.join("docs")).unwrap();
    std::fs::write(repo.join("docs/SPEC.md"), SPEC).unwrap();
    // `before` runs first, as nobody, to put the task where the verb can
    // act on it.
    let writes: &[(&[&str], &[&str])] = &[
        (&[], &["comment", "<id>", "a note"]),
        (&[], &["attach", "<id>", "note.txt"]),
        (&[], &["start", "<id>"]),
        (&[], &["block", "<id>", "--reason", "waiting on a part"]),
        (&[], &["drop", "<id>"]),
        (&["block", "<id>", "--reason", "held"], &["reopen", "<id>"]),
        (&[], &["dep", "add", "<id>", "--needs", &needed]),
        (&["dep", "add", "<id>", "--needs", &needed], &["dep", "rm", "<id>", &needed]),
        (&[], &["cover", "<id>", "docs/SPEC.md#sp-close-gate"]),
        (&[], &["set", "<id>", "--seq", "40"]),
        (&[], &["close", "<id>"]),
    ];
    for (n, (before, verb)) in writes.iter().enumerate() {
        let id = add_task(&repo, &format!("Written to by verb {n}"));
        let with_id =
            |args: &[&str]| -> Vec<String> { args.iter().map(|a| a.replace("<id>", &id)).collect() };
        if !before.is_empty() {
            meshwork(&repo).args(with_id(before)).assert().success();
        }
        let author = format!("claude (w{n})");
        meshwork(&repo)
            .env("MESHWORK_AUTHOR", &author)
            .args(with_id(verb))
            .assert()
            .success();
        let out = as_session(&repo, &author, &["lint", "--session"]);
        let rows = finding_rows(&out);
        assert!(rows.iter().all(|l| l.contains(&id)), "{verb:?}:\n{out}");
        assert_eq!(
            out.lines().last().unwrap(),
            session_tail(&repo, 1, rows.len()),
            "{verb:?}"
        );
    }

    // A close the verify refuses still writes its attempt to the file.
    let unfinished = add_id(&repo, &["add", "Unfinished", "--verify", "exists nope.txt"]);
    let refused = "claude (refused)";
    meshwork(&repo)
        .env("MESHWORK_AUTHOR", refused)
        .args(["close", &unfinished])
        .assert()
        .failure();
    let out = as_session(&repo, refused, &["lint", "--session"]);
    assert!(out.lines().last().unwrap().contains("for the 1 task(s)"), "{out}");

    // An import's tasks are the session's too.
    std::fs::write(
        repo.join("TODO.md"),
        "# TODO\n\n## Now\n\n- [ ] **Carry the crate**\n- [ ] **Seal the door**\n",
    )
    .unwrap();
    let importer = "claude (importer)";
    as_session(&repo, importer, &["import", "todo", "TODO.md"]);
    let out = as_session(&repo, importer, &["lint", "--session"]);
    assert!(out.lines().last().unwrap().contains("for the 2 task(s)"), "{out}");

    // A verb that only reads puts nothing in it.
    let reader = "claude (reader)";
    as_session(&repo, reader, &["show", &needed]);
    as_session(&repo, reader, &["ready"]);
    assert_eq!(
        as_session(&repo, reader, &["lint", "--session"]),
        format!("{}\n", session_tail(&repo, 0, 0))
    );
}
