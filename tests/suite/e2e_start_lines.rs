// What `start` prints under its transition line — the moment an agent
// commits to a task is the moment a line about that task gets read.

/// A task with `docs:` links says so at `start`: the count, and the call
/// that prints them. A task with none prints the transition and no more.
#[test]
fn start_names_linked_docs() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    std::fs::write(
        repo.join("docs/SPEC.md"),
        "# Spec\n\n## Doors\n\n## Hinges\n",
    )
    .unwrap();

    let two = add_id(
        &repo,
        &[
            "add", "Fix the door check", "--docs", "docs/SPEC.md#doors", "--docs",
            "docs/SPEC.md#hinges", "--verify", "true",
        ],
    );
    let out = stdout_of(&meshwork(&repo).args(["start", &two, "--as", "maya"]).assert().success());
    assert_eq!(
        out,
        format!("{two} open→doing\ndocs: 2 linked — show {two} --docs prints them\n")
    );

    let one = add_id(
        &repo,
        &["add", "Oil the hinge", "--docs", "docs/SPEC.md#hinges", "--verify", "true"],
    );
    let out = stdout_of(&meshwork(&repo).args(["start", &one, "--as", "maya"]).assert().success());
    assert_eq!(
        out,
        format!("{one} open→doing\ndocs: 1 linked — show {one} --docs prints it\n")
    );

    let none = add_task(&repo, "No links");
    let out = stdout_of(&meshwork(&repo).args(["start", &none, "--as", "maya"]).assert().success());
    assert_eq!(out, format!("{none} open→doing\n"));

    // `--json` carries the count, zero included; the other transitions
    // carry no such key.
    let linked = add_id(
        &repo,
        &["add", "Hang the door", "--docs", "docs/SPEC.md#doors", "--verify", "true"],
    );
    let out = stdout_of(
        &meshwork(&repo)
            .args(["start", &linked, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["data"]["docs"], 1, "{out}");
    let out = stdout_of(
        &meshwork(&repo)
            .args(["block", &linked, "--reason", "waiting on the frame", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["data"].get("docs").is_none(), "{out}");
}

/// `start` lists the live tasks that name this one, or that it names, with
/// no edge between them — the rows `lint`'s `implicit-edge` reports, shown
/// when a task is picked up — and says what to do with them. It never
/// refuses on them, and with none it prints nothing more.
#[test]
fn start_shows_unwired_mentions() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);

    let rig = add_task(&repo, "Tune the rig");
    meshwork(&repo).args(["start", &rig]).assert().success();
    let wired = add_task(&repo, "Order the sensor");
    let finished = add_task(&repo, "Calibrate the scale");
    meshwork(&repo).args(["close", &finished]).assert().success();
    // The run names three tasks in its body: one with no edge, one it
    // relates to, one that is done.
    let run = add_id(
        &repo,
        &[
            "add", "Run the benchmark", "--relates", &wired, "--verify", "true", "--body",
            &format!("Uses the rig from {rig}, the sensor of {wired} and the scale of {finished}."),
        ],
    );
    // And an open task names the run, the other way round.
    let allocator = add_id(
        &repo,
        &[
            "add", "Fix the allocator", "--verify", "true", "--body",
            &format!("Would change what {run} measures."),
        ],
    );

    let out = stdout_of(&meshwork(&repo).args(["start", &run, "--as", "maya"]).assert().success());
    let mut rows = [
        format!("  {allocator}  Fix the allocator  [open]"),
        format!("  {rig}  Tune the rig  [doing]"),
    ];
    rows.sort();
    assert_eq!(
        out,
        format!(
            "{run} open→doing\n\
             named with no edge between them (2) — `dep add {run} --needs <that>` if this \
             cannot run first, `set {run} --relates <that>` if it can:\n{}\n{}\n",
            rows[0], rows[1]
        )
    );
    assert!(file_text(&repo, &run).contains("status: doing"));

    // The same pairs lint reports, read from this task's side.
    let lint = meshwork(&repo)
        .args(["lint", "--explain", "implicit-edge"])
        .assert();
    let lint = format!("{}{}", stdout_of(&lint), stderr_of(&lint));
    assert!(lint.contains("2 implicit-edge findings"), "{lint}");
    assert!(
        lint.contains(&format!("warning[implicit-edge] {run}: names {rig} in body")),
        "{lint}"
    );
    assert!(
        lint.contains(&format!("warning[implicit-edge] {allocator}: names {run} in body")),
        "{lint}"
    );
    assert!(!lint.contains(&format!("names {wired}")), "{lint}");

    // Wire one and it leaves the list; `--json` carries what remains.
    meshwork(&repo).args(["reopen", &run]).assert().success();
    meshwork(&repo).args(["dep", "add", &run, &rig]).assert().success();
    let out = stdout_of(
        &meshwork(&repo)
            .args(["start", &run, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v["data"]["unwired"],
        serde_json::json!([{ "id": allocator, "status": "open", "title": "Fix the allocator" }]),
        "{out}"
    );

    // Nothing named, nothing listed.
    let out = stdout_of(&meshwork(&repo).args(["start", &wired, "--as", "maya"]).assert().success());
    assert_eq!(out, format!("{wired} open→doing\n"));
}

/// The ids `start <id> --json` lists as unwired, sorted.
fn unwired_ids(repo: &Path, id: &str) -> Vec<String> {
    let out = stdout_of(&meshwork(repo).args(["start", id, "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let mut ids: Vec<String> = v["data"]["unwired"]
        .as_array()
        .unwrap_or_else(|| panic!("no unwired list: {out}"))
        .iter()
        .map(|u| u["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

/// `start` reads its unwired rows from the store it has parsed and
/// registers no view, and the rows are still `implicit-edge`'s: over a
/// store with a mention in every field — wired and unwired, live and done,
/// a `lint --fix` log line among them — each task's list is the pairs
/// `lint` names with that task on either end.
#[test]
fn start_unwired_listing_matches_implicit_edge_without_views() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let add_naming = |title: &str, extra: &[&str], body: &str| {
        let mut args = vec!["add", title, "--verify", "true", "--body", body];
        args.extend_from_slice(extra);
        add_id(&repo, &args)
    };

    let hub = add_task(&repo, "The hub");
    // One unwired mention per field.
    let in_body = add_naming("Names it in the body", &[], &format!("Behind {hub}."));
    let in_handoff = add_task(&repo, "Names it in the handoff");
    meshwork(&repo)
        .args(["set", &in_handoff, "--handoff", &format!("pick up after {hub}")])
        .assert()
        .success();
    let in_comment = add_task(&repo, "Names it in a comment");
    meshwork(&repo)
        .args(["comment", &in_comment, &format!("{hub} changes this"), "--as", "t"])
        .assert()
        .success();
    let in_log = add_task(&repo, "Names it in a log note");
    meshwork(&repo)
        .args(["block", &in_log, "--reason", &format!("waiting on {hub}")])
        .assert()
        .success();
    // A line `lint --fix` wrote is provenance and never counts alone; it
    // counts once a hand-written note carries the id too, even run into
    // another word.
    let fix_line = format!("- 2026-10-04T10:00Z lint --fix: needs now zz-0000000, was {hub}\n");
    let fix_only = add_task(&repo, "Names it in a fix line only");
    append(&task_file(&repo, &fix_only), &fix_line);
    let fix_and_hand = add_task(&repo, "Names it in a fix line and a hand line");
    append(
        &task_file(&repo, &fix_and_hand),
        &format!("{fix_line}- 2026-10-04T10:01Z see also pre{hub}\n"),
    );
    // Wired, by an edge of each kind and in each direction.
    let body = format!("Beside {hub}.");
    add_naming("Relates to it", &["--relates", &hub], &body);
    add_naming("Needs it", &["--needs", &hub], &body);
    add_naming("Filed from it", &["--from", &hub], &body);
    add_naming("Under it", &["--parent", &hub], &body);
    let related_back = add_naming("It relates to this one", &[], &body);
    meshwork(&repo)
        .args(["set", &hub, "--relates", &related_back])
        .assert()
        .success();
    // Done at either end.
    let done_naming = add_naming("Named it, and is done", &[], &body);
    meshwork(&repo).args(["close", &done_naming]).assert().success();
    let done_named = add_task(&repo, "Done, and named by it");
    meshwork(&repo).args(["close", &done_named]).assert().success();
    // And the hub names a live task and the done one.
    let named = add_task(&repo, "Named by it");
    meshwork(&repo)
        .args(["set", &hub, "--body", &format!("Uses {named} and {done_named}.")])
        .assert()
        .success();

    // What lint names, as (source, target).
    let lint = stdout_of(&meshwork(&repo).args(["lint", "--json"]).assert());
    let v: serde_json::Value = serde_json::from_str(&lint).unwrap();
    let pairs: Vec<(String, String)> = v["data"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["code"] == "implicit-edge")
        .map(|f| {
            let message = f["message"].as_str().unwrap();
            let target = message.strip_prefix("names ").unwrap();
            let target = target.split_once(" in ").unwrap().0;
            (f["subject"].as_str().unwrap().to_string(), target.to_string())
        })
        .collect();
    let around = |id: &str| {
        let mut far: Vec<String> = pairs
            .iter()
            .filter_map(|(src, dst)| match (src == id, dst == id) {
                (true, _) => Some(dst.clone()),
                (_, true) => Some(src.clone()),
                _ => None,
            })
            .collect();
        far.sort();
        far.dedup();
        far
    };

    // The hub's list, spelled out so that the equality below cannot hold
    // between two empty lists.
    let mut expected = vec![
        in_body.clone(),
        in_handoff.clone(),
        in_comment.clone(),
        in_log.clone(),
        fix_and_hand.clone(),
        named.clone(),
    ];
    expected.sort();
    assert_eq!(around(&hub), expected, "lint's pairs around the hub:\n{lint}");
    assert_eq!(unwired_ids(&repo, &hub), expected);

    // Every other task `start` takes lists what lint names around it.
    for id in [&in_body, &in_handoff, &in_comment, &fix_only, &fix_and_hand, &named, &related_back] {
        assert_eq!(unwired_ids(&repo, id), around(id), "around {id}:\n{lint}");
    }

    // No view is registered on the way: the path from the verb to the scan
    // opens no session, registers nothing and runs no query.
    let verb = include_str!("../../src/cli/transition.rs");
    let scan = include_str!("../../src/unwired.rs");
    for engine in ["lint_views", "crate::views", "session_for", "datafusion", "query_blocking"] {
        assert!(!verb.contains(engine), "src/cli/transition.rs names {engine}");
        assert!(!scan.contains(engine), "src/unwired.rs names {engine}");
    }
}
