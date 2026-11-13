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
    let out = stdout_of(&meshwork(&repo).args(["start", &two]).assert().success());
    assert_eq!(
        out,
        format!("{two} open→doing\ndocs: 2 linked — show {two} --docs prints them\n")
    );

    let one = add_id(
        &repo,
        &["add", "Oil the hinge", "--docs", "docs/SPEC.md#hinges", "--verify", "true"],
    );
    let out = stdout_of(&meshwork(&repo).args(["start", &one]).assert().success());
    assert_eq!(
        out,
        format!("{one} open→doing\ndocs: 1 linked — show {one} --docs prints it\n")
    );

    let none = add_task(&repo, "No links");
    let out = stdout_of(&meshwork(&repo).args(["start", &none]).assert().success());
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

    let out = stdout_of(&meshwork(&repo).args(["start", &run]).assert().success());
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
    let out = stdout_of(&meshwork(&repo).args(["start", &wired]).assert().success());
    assert_eq!(out, format!("{wired} open→doing\n"));
}
