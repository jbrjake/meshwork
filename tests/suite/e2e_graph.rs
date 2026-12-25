// e2e part-file: graph verbs — dep add/rm, tree/why/blocked (M1).
// Included by e2e.rs.

/// PLAN 1.2 / MW-B8, C2: tree walks parent edges downward at any depth
/// with cosmetic level names; why prints the frontier of actually-open
/// blockers; blocked lists reasons. All three golden-pinned.
#[test]
fn tree_why_blocked_golden() {
    let (_g, repo) = fixture_repo("alpha");

    // tree: the 5-deep chain renders with level names by absolute depth.
    let tree = stdout_of(
        &meshwork(&repo)
            .args(["tree", "az-s4g0", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let child = |node: &serde_json::Value, id: &str| -> serde_json::Value {
        node["children"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap_or_else(|| panic!("{id} not under {}", node["id"]))
            .clone()
    };
    let root = &v["data"];
    assert_eq!(root["id"], "az-s4g0");
    assert_eq!(root["level"], "saga");
    let epic = child(root, "az-e9p2");
    assert_eq!(epic["level"], "epic");
    assert_eq!(
        epic["children"].as_array().unwrap().len(),
        2,
        "the epic has a second branch (az-e2f6)"
    );
    let sprint = child(&epic, "az-spr7");
    let story = child(&sprint, "az-st0r");
    let leaf = child(&story, "az-t5k1");
    assert_eq!(leaf["id"], "az-t5k1", "5-deep chain intact");
    assert_eq!(leaf["level"], serde_json::Value::Null, "past the names");
    crate::common::assert_golden("tree-alpha.json", &tree);

    // Text mode: indentation + level names, no JSON noise.
    let text = stdout_of(&meshwork(&repo).args(["tree", "az-s4g0"]).assert().success());
    assert!(text.contains("[saga]") && text.contains("[story]"), "{text}");

    // why: frontier only — both unmet deps are in-progress leaves.
    let why = stdout_of(
        &meshwork(&repo)
            .args(["why", "az-v4g9", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&why).unwrap();
    let ids: Vec<&str> = v["data"]["frontier"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f["id"].as_str())
        .collect();
    assert_eq!(ids, ["az-d0w1", "az-t5k1"], "frontier, sorted: {why}");
    crate::common::assert_golden("why-alpha.json", &why);

    // Unresolved cross-repo deps surface as conservative frontier entries.
    let why_x = stdout_of(
        &meshwork(&repo)
            .args(["why", "az-x9b2", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&why_x).unwrap();
    assert_eq!(v["data"]["frontier"][0]["ref"], "beta#bz-c0r3");
    assert_eq!(v["data"]["frontier"][0]["unresolved"], true);

    // A met dep means an empty frontier.
    let why_ok = stdout_of(
        &meshwork(&repo)
            .args(["why", "az-n33d", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&why_ok).unwrap();
    assert_eq!(v["data"]["frontier"].as_array().unwrap().len(), 0);

    // blocked: the one blocked task with its reason.
    let blocked = stdout_of(&meshwork(&repo).args(["blocked", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&blocked).unwrap();
    assert_eq!(v["data"]["rows"][0]["id"], "az-b10k");
    assert!(v["data"]["rows"][0]["blocked_reason"]
        .as_str()
        .unwrap()
        .contains("datafusion 52"));
    crate::common::assert_golden("blocked-alpha.json", &blocked);
}

/// PLAN 1.1 / MW-B1: edge edits without opening the file — validated,
/// one-line diffs, reflected in the SQL tables.
#[test]
fn dep_edit() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let tx = add_task(&repo, "X depends on things");
    let ty = add_task(&repo, "Y the dependency");
    let tz = add_task(&repo, "Z another dependency");

    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &ty])
        .assert()
        .success();
    let text = std::fs::read_to_string(task_file(&repo, &tx)).unwrap();
    assert!(text.contains(&format!("needs: [{ty}]")), "{text}");

    // Ready now excludes x (y is open).
    let ready = stdout_of(&meshwork(&repo).arg("ready").assert().success());
    assert!(!ready.lines().any(|l| l.starts_with(&tx)), "{ready}");

    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &tz])
        .assert()
        .success();
    let text = std::fs::read_to_string(task_file(&repo, &tx)).unwrap();
    assert!(text.contains(&format!("needs: [{ty}, {tz}]")), "{text}");

    // Guardrails: duplicates, self-deps, and dangling targets refuse.
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &ty])
        .assert()
        .failure()
        .stderr(predicates::str::contains("already"));
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &tx])
        .assert()
        .failure();
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", "wo-none"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("wo-none"));
    // Cross-repo targets are the registry's business — allowed here.
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", "beta#bz-c0r3"])
        .assert()
        .success();

    // The edge lands in the tables.
    let q = stdout_of(
        &meshwork(&repo)
            .args(["q", &format!("SELECT count(*) FROM edges WHERE src_gid='work#{tx}' AND kind='needs'")])
            .assert()
            .success(),
    );
    assert!(q.contains('3'), "{q}");

    // rm: down to one, then to none — the key line disappears entirely.
    meshwork(&repo)
        .args(["dep", "rm", &tx, "--needs", &ty])
        .assert()
        .success();
    meshwork(&repo)
        .args(["dep", "rm", &tx, "--needs", "beta#bz-c0r3"])
        .assert()
        .success();
    let json = stdout_of(
        &meshwork(&repo)
            .args(["dep", "rm", &tx, "--needs", &tz, "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["verb"], "dep");
    let text = std::fs::read_to_string(task_file(&repo, &tx)).unwrap();
    assert!(!text.contains("needs:"), "empty list drops the key: {text}");

    meshwork(&repo)
        .args(["dep", "rm", &tx, "--needs", &ty])
        .assert()
        .failure()
        .stderr(predicates::str::contains("not"));
}

/// mw-nzeezr8: `dep add`/`dep rm` on a task whose `needs:` is block style
/// (the shape `add --batch` preserves) must replace the whole block —
/// stranding the old `  - item` lines under a new flow-style line makes
/// the file invalid YAML while the verb reports success.
#[test]
fn dep_add_block_style_needs() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let tx = add_task(&repo, "X depends on things");
    let ty = add_task(&repo, "Y the dependency");
    let tz = add_task(&repo, "Z another dependency");

    // Seed a flow-style dep, then hand-convert it to block style — a legal
    // hand-edit and exactly what a batch-imported store looks like.
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &ty])
        .assert()
        .success();
    let path = task_file(&repo, &tx);
    let to_block = |repo: &Path, needs: &[&str]| {
        let text = std::fs::read_to_string(task_file(repo, &tx)).unwrap();
        let flow = format!("needs: [{}]", needs.join(", "));
        let block = format!(
            "needs:\n{}",
            needs
                .iter()
                .map(|n| format!("  - {n}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(text.contains(&flow), "precondition: {text}");
        std::fs::write(task_file(repo, &tx), text.replace(&flow, &block)).unwrap();
    };
    to_block(&repo, &[&ty]);

    // add: the block collapses into one valid flow line, nothing stranded.
    meshwork(&repo)
        .args(["dep", "add", &tx, "--needs", &tz])
        .assert()
        .success();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&format!("needs: [{ty}, {tz}]")), "{text}");
    assert!(
        !text.contains(&format!("  - {ty}")),
        "old block item stranded: {text}"
    );

    // The file still parses: both edges land in the tables.
    let q = stdout_of(
        &meshwork(&repo)
            .args([
                "q",
                &format!("SELECT count(*) FROM edges WHERE src_gid='work#{tx}' AND kind='needs'"),
            ])
            .assert()
            .success(),
    );
    assert!(q.contains('2'), "{q}");

    // rm from block style down to one, then to none: the key and every
    // block item disappear — no orphaned `  - id` lines below.
    to_block(&repo, &[&ty, &tz]);
    meshwork(&repo)
        .args(["dep", "rm", &tx, "--needs", &tz])
        .assert()
        .success();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&format!("needs: [{ty}]")), "{text}");
    assert!(!text.contains(&format!("  - {tz}")), "{text}");

    to_block(&repo, &[&ty]);
    meshwork(&repo)
        .args(["dep", "rm", &tx, "--needs", &ty])
        .assert()
        .success();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("needs:"), "empty list drops the key: {text}");
    assert!(!text.contains(&format!("- {ty}")), "orphaned item: {text}");
}

/// `why` on a ready task answers the other half of "why is this not
/// next": its placement and lane from the graph view; on an umbrella it
/// says what hides it; on a blocked task the frontier stays the answer.
/// The JSON carries the placement on every task.
#[test]
fn why_prints_placement() {
    let (_g, repo) = fixture_repo("alpha");

    // az-q2r4: unranked, needed by az-cw55 (seq 30) and az-z7a1 — a
    // prerequisite placed behind its dependent, in a three-task lane.
    let text = stdout_of(&meshwork(&repo).args(["why", "az-q2r4"]).assert().success());
    assert!(text.contains("nothing blocking"), "{text}");
    for needle in [
        "place unranked",
        "inherit 30",
        "needs-behind",
        "unlocks 2",
        "lane az-cw55 (3 tasks)",
    ] {
        assert!(text.contains(needle), "{needle} in: {text}");
    }
    let js = stdout_of(
        &meshwork(&repo)
            .args(["why", "az-q2r4", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(
        v["data"]["placement"],
        serde_json::json!({
            "place": 999_999, "inherit": 30, "needs_behind": true,
            "unlock": 2, "depth": 1, "lane": "alpha#az-cw55", "lane_size": 3,
            "needed_by_open": 2, "needed_by_foreign": 0,
            "live_children": 0, "ready": true, "stores": 1
        }),
        "{v}"
    );

    // az-n33d: ranked, nothing needs it, off the live graph.
    let text = stdout_of(&meshwork(&repo).args(["why", "az-n33d"]).assert().success());
    assert!(text.contains("place 20") && text.contains("inherit 20"), "{text}");
    assert!(text.contains("unlocks 0") && text.contains("lane none"), "{text}");
    assert!(!text.contains("needs-behind"), "{text}");

    // az-s4g0: the saga umbrella — nothing blocks it, its live child hides it.
    let text = stdout_of(&meshwork(&repo).args(["why", "az-s4g0"]).assert().success());
    assert!(text.contains("hidden: 1 live child"), "{text}");
    assert!(!text.contains("place "), "an umbrella has no placement line: {text}");

    // az-v4g9: blocked by two doing leaves — the frontier, no placement line.
    let text = stdout_of(&meshwork(&repo).args(["why", "az-v4g9"]).assert().success());
    assert!(text.contains("blocked by 2"), "{text}");
    assert!(!text.contains("place "), "{text}");
    let js = stdout_of(
        &meshwork(&repo)
            .args(["why", "az-v4g9", "--json"])
            .assert()
            .success(),
    );
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["data"]["placement"]["ready"], false, "{v}");
    assert_eq!(v["data"]["placement"]["lane"], "alpha#az-d0w1", "{v}");
    assert_eq!(v["data"]["placement"]["lane_size"], 4, "{v}");
}

/// What other stores wait on is written in their files, so a store's own
/// rows count none of it. With a registry `why` takes the task's placement
/// from the union — the `graph` row `portfolio q` gives — and says how many
/// stores that was; prime's `unlocks most` is this store's task the union
/// counts highest. A need written under the repo's former name counts and
/// a finished task's need does not. With no registry both are the store's
/// own.
#[test]
fn why_counts_what_other_stores_wait_on() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let repos = portfolio.join("repos.toml");
    let text = std::fs::read_to_string(&repos).unwrap();
    assert!(text.contains("name = \"beta\"\n"));
    std::fs::write(&repos, text.replace("name = \"beta\"\n", "name = \"beta\"\naliases = [\"bravo\"]\n"))
        .unwrap();
    let add = |title: &str, extra: &[&str]| {
        first_line(&at(&beta, &portfolio, &[&["add", title, "--verify", "true"], extra].concat()))
    };
    let base = add("Alpha waits on this", &[]);
    let local = add("Beta waits on this", &[]);
    add("Waits in beta", &["--needs", &local]);
    // Two of alpha's live tasks need it, one under beta's former name; a
    // third waits on the first of them; a finished one needed it once.
    write_waiting(&alpha, "az-w41t01", "open", &format!("beta#{base}"));
    write_waiting(&alpha, "az-w41t02", "open", "az-w41t01");
    write_waiting(&alpha, "az-w41t03", "blocked", &format!("bravo#{base}"));
    write_waiting(&alpha, "az-w41t04", "done", &format!("beta#{base}"));

    let json = |repo: &Path, args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&at(repo, &portfolio, args)).unwrap()
    };
    let columns = ["unlock", "depth", "needed_by_open", "needed_by_foreign", "lane", "lane_size"];
    let sql = format!("SELECT {} FROM graph WHERE gid = 'beta#{base}'", columns.join(", "));
    let union = json(&beta, &["portfolio", "q", &sql, "--json"])["data"]["rows"][0].clone();
    assert_eq!(union, serde_json::json!([3, 2, 2, 2, "alpha#az-w41t01", 4]), "the union's row");

    let why = json(&beta, &["why", &base, "--json"]);
    let placement = &why["data"]["placement"];
    for (column, cell) in columns.iter().zip(union.as_array().unwrap()) {
        assert_eq!(&placement[*column], cell, "{column}: {placement}");
    }
    assert_eq!(placement["stores"], 2, "alpha and beta; gamma has no checkout: {placement}");
    let text = at(&beta, &portfolio, &["why", &base]);
    let line = "unlocks 3 (depth 2) \u{b7} lane alpha#az-w41t01 (4 tasks) \u{b7} over 2 of 3 stores";
    assert!(text.contains(line), "{text}");

    let top = json(
        &beta,
        &["portfolio", "q", "SELECT id, unlock FROM graph WHERE repo = 'beta' AND unlock > 0 ORDER BY unlock DESC, id LIMIT 1", "--json"],
    );
    assert_eq!(top["data"]["rows"][0], serde_json::json!([base, 3]), "the union's top unlocker in beta");
    let pulse = json(&beta, &["prime", "--json"])["data"]["pulse"].clone();
    assert_eq!(pulse["top_unlocker"], serde_json::json!({ "id": base, "unlock": 3 }), "{pulse}");
    let prime = at(&beta, &portfolio, &["prime"]);
    let graph = prime.lines().find(|l| l.starts_with("- graph:")).unwrap_or_else(|| panic!("{prime}"));
    assert!(graph.contains(&format!("unlocks most {base} (3)")), "{graph}");

    // One store sees no other store's needs, and says nothing of stores.
    let alone = |args: &[&str]| {
        stdout_of(&meshwork(&beta).env("MESHWORK_TODAY", "2026-09-07").args(args).assert().success())
    };
    let text = alone(&["why", &base]);
    assert!(text.contains("unlocks 0 (depth 0) \u{b7} lane none"), "{text}");
    assert!(!text.contains("stores"), "{text}");
    let v: serde_json::Value = serde_json::from_str(&alone(&["why", &base, "--json"])).unwrap();
    let placement = &v["data"]["placement"];
    assert_eq!(placement["unlock"], 0, "{placement}");
    assert_eq!(placement["needed_by_foreign"], 0, "{placement}");
    assert_eq!(placement["stores"], 1, "{placement}");
    let prime = alone(&["prime"]);
    let graph = prime.lines().find(|l| l.starts_with("- graph:")).unwrap_or_else(|| panic!("{prime}"));
    assert!(graph.contains(&format!("unlocks most {local} (1)")), "{graph}");
}

/// `why` is a verb of one store. A sibling the union cannot load — a store
/// on a format this binary does not read, as a project that pins a newer
/// release has — costs the placement its count of that store and nothing
/// more: `why` answers from its own store, and the line says how many of
/// the registered stores it was counted over. A blocked task's answer has
/// no placement in it and reads no other store at all. The verbs that
/// answer for the union still refuse a store they cannot read.
#[test]
fn why_answers_when_a_sibling_store_does_not_load() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let add = |extra: &[&str]| {
        first_line(&at(&beta, &portfolio, &[&["add", "Work in beta", "--verify", "true"], extra].concat()))
    };
    let ready = add(&[]);
    let waiting = add(&["--needs", &ready]);
    let whole = at(&beta, &portfolio, &["why", &ready]);
    assert!(whole.contains("over 2 of 3 stores"), "{whole}");

    let config = alpha.join("docs/meshwork/config.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(text.contains("alias = \"az\"\n"), "{text}");
    std::fs::write(&config, text.replace("alias = \"az\"\n", "alias = \"az\"\nformat = 99\n")).unwrap();

    let why = |args: &[&str]| meshwork(&beta).env("MESHWORK_PORTFOLIO", &portfolio).args(args).assert();
    let answered = why(&["why", &ready]).success();
    let text = stdout_of(&answered);
    assert!(text.contains("nothing blocking"), "{text}");
    assert!(text.contains("unlocks 1 (depth 1)"), "its own store's edges: {text}");
    assert!(text.contains("over 1 of 3 stores"), "{text}");
    assert_eq!(stderr_of(&answered), "", "a sibling's trouble is not this verb's to report");
    let json: serde_json::Value =
        serde_json::from_str(&stdout_of(&why(&["why", &ready, "--json"]).success())).unwrap();
    assert_eq!(json["data"]["placement"]["stores"], 1, "{json}");

    let blocked = stdout_of(&why(&["why", &waiting]).success());
    assert!(blocked.contains(&format!("{waiting} blocked by 1:")), "{blocked}");

    let union = stderr_of(&why(&["portfolio", "q", "SELECT count(*) FROM tasks"]).failure());
    assert!(union.contains("alpha") && union.contains("format 99"), "{union}");
}
