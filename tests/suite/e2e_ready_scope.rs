// A stated focus for the queue: `ready` and `prime` take `--cat`,
// `--label`, `--under` and `--for`, combined as AND, and keep only the
// ready tasks inside them — saying what the scope was and how many ready
// tasks fall outside it.

/// Seven tasks, five of them ready: the umbrella and its child are hidden
/// behind a live descendant. Returns the ids in filing order.
fn scope_store(repo: &Path) -> [String; 7] {
    init_store(repo);
    let add = |title: &str, extra: &[&str]| {
        add_id(repo, &[&["add", title, "--verify", "true"], extra].concat())
    };
    let api = add("Write the API page", &["--cat", "docs/api", "--label", "p0", "--seq", "10"]);
    let guide = add("Write the guide", &["--cat", "docs", "--seq", "20"]);
    let old = add("Sweep the old docs", &["--cat", "docs-old", "--label", "p0", "--seq", "30"]);
    let umbrella = add("Ship the engine", &["--cat", "engine", "--seq", "40"]);
    let child = add(
        "Fix the spill",
        &["--cat", "engine/spill", "--label", "p0", "--parent", &umbrella, "--seq", "50"],
    );
    let leaf = add("Measure the spill", &["--parent", &child, "--seq", "60"]);
    let loose = add("Unfiled", &["--seq", "70"]);
    [api, guide, old, umbrella, child, leaf, loose]
}

/// The ids `ready <args>` lists, in order, and its scope line when it has one.
fn scoped_ready(repo: &Path, args: &[&str]) -> (Vec<String>, Option<String>) {
    let out = stdout_of(&meshwork(repo).arg("ready").args(args).assert().success());
    let scope = out.lines().find(|l| l.starts_with("scope: ")).map(str::to_string);
    let ids = out
        .lines()
        .filter(|l| l.starts_with("wo-"))
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect();
    (ids, scope)
}

#[test]
fn ready_scoped_to_focus() {
    let (_g, repo) = git_repo("work");
    let store = scope_store(&repo);
    let [api, guide, old, umbrella, _child, leaf, loose] = store.each_ref().map(String::as_str);
    let line = |flags: &str, inside: usize| {
        Some(format!("scope: {flags} \u{2014} {inside} of 5 ready ({} outside)", 5 - inside))
    };

    // No flag: the queue as it was, byte for byte — no scope line.
    let (ids, scope) = scoped_ready(&repo, &[]);
    assert_eq!(ids, [api, guide, old, leaf, loose]);
    assert_eq!(scope, None);

    // --cat is whole-segment: `docs` takes `docs/api`, never `docs-old`,
    // and a task with no category is in no category.
    let (ids, scope) = scoped_ready(&repo, &["--cat", "docs"]);
    assert_eq!(ids, [api, guide]);
    assert_eq!(scope, line("--cat docs", 2));

    // --label is the label, whole.
    let (ids, scope) = scoped_ready(&repo, &["--label", "p0"]);
    assert_eq!(ids, [api, old], "the labelled child is not ready and is not listed");
    assert_eq!(scope, line("--label p0", 2));

    // --under is the task and everything beneath it, at any depth.
    let (ids, scope) = scoped_ready(&repo, &["--under", umbrella]);
    assert_eq!(ids, [leaf]);
    assert_eq!(scope, line(&format!("--under {umbrella}"), 1));
    let (ids, _) = scoped_ready(&repo, &["--under", leaf]);
    assert_eq!(ids, [leaf], "a task is under itself");

    // The flags combine as AND, and print in one order however typed.
    let (ids, scope) = scoped_ready(&repo, &["--label", "p0", "--cat", "docs"]);
    assert_eq!(ids, [api]);
    assert_eq!(scope, line("--cat docs --label p0", 1));

    // Nothing inside: said, with what lies outside.
    let out = stdout_of(&meshwork(&repo).args(["ready", "--cat", "ops"]).assert().success());
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        ["scope: --cat ops \u{2014} 0 of 5 ready (5 outside)", "nothing ready in this scope"],
        "{out}"
    );

    // A scope that names no task is refused, not read as empty.
    let err = stderr_of(&meshwork(&repo).args(["ready", "--under", "wo-n0pe"]).assert().failure());
    assert!(err.contains("--under") && err.contains("wo-n0pe"), "{err}");

    // --json: the rows inside, and the scope beside them; null when unscoped.
    let json = |args: &[&str]| -> serde_json::Value {
        let out = meshwork(&repo).args(["ready", "--json"]).args(args).assert().success();
        serde_json::from_str(&stdout_of(&out)).unwrap()
    };
    let v = json(&["--cat", "docs"]);
    let ids: Vec<&str> =
        v["data"]["rows"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [api, guide], "{v}");
    assert_eq!(v["data"]["total"], 2, "{v}");
    assert_eq!(
        v["data"]["scope"],
        serde_json::json!({ "cat": "docs", "label": null, "under": null, "for": null,
            "ready_outside": 3 }),
        "{v}"
    );
    assert!(json(&[])["data"]["scope"].is_null());
}

/// `prime` takes the same flags: its next block and also-ready are the
/// scope's, its weather is the whole store's.
#[test]
fn ready_scoped_to_focus_in_prime() {
    let (_g, repo) = git_repo("work");
    let store = scope_store(&repo);
    let [api, _guide, old, umbrella, _child, leaf, _loose] = store.each_ref().map(String::as_str);
    let prime = |args: &[&str]| stdout_of(&meshwork(&repo).arg("prime").args(args).assert().success());
    let whole = "ready 5 of 7 open";

    // Unscoped: no scope line, and the lowest seq leads.
    let out = prime(&[]);
    assert!(!out.contains("scope: "), "{out}");
    assert!(out.contains(&format!("next \u{2192} {api} Write the API page\n")), "{out}");
    assert!(out.contains(whole), "{out}");

    // Under a parent: the scope line sits directly above `next →`, which
    // is the first ready task inside; nothing else is also-ready.
    let out = prime(&["--under", umbrella]);
    let at = line_at(&out, &format!("scope: --under {umbrella} \u{2014} 1 of 5 ready (4 outside)"));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[at + 1], format!("next \u{2192} {leaf} Measure the spill"), "{out}");
    assert!(!out.contains("also ready"), "{out}");
    assert!(out.contains(whole), "the weather is the whole store's:\n{out}");

    // By label: next and also-ready are both inside.
    let out = prime(&["--label", "p0"]);
    let at = line_at(&out, "scope: --label p0 \u{2014} 2 of 5 ready (3 outside)");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[at + 1], format!("next \u{2192} {api} Write the API page"), "{out}");
    let also = line_at(&out, "also ready (1 more, top 1):");
    assert_eq!(lines[also + 1], format!("- {old} Sweep the old docs"), "{out}");

    // Nothing inside: the line says so and there is no next block.
    let out = prime(&["--cat", "ops"]);
    line_at(&out, "scope: --cat ops \u{2014} 0 of 5 ready (5 outside)");
    assert!(!out.contains("next \u{2192} ") && !out.contains("also ready"), "{out}");

    let err = stderr_of(&meshwork(&repo).args(["prime", "--under", "wo-n0pe"]).assert().failure());
    assert!(err.contains("--under") && err.contains("wo-n0pe"), "{err}");

    let out = meshwork(&repo).args(["prime", "--json", "--label", "p0"]).assert().success();
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    assert_eq!(v["data"]["next"]["id"], api, "{v}");
    assert_eq!(v["data"]["ready_total"], 2, "{v}");
    assert_eq!(v["data"]["scope"]["label"], "p0", "{v}");
    assert_eq!(v["data"]["scope"]["ready_outside"], 3, "{v}");
    let out = meshwork(&repo).args(["prime", "--json"]).assert().success();
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    assert!(v["data"]["scope"].is_null(), "{v}");
}

/// A scope narrows this store's ready tasks. An ask another repo has
/// waited on past the triage age is not one of them, and still leads.
#[test]
fn ready_scoped_to_focus_leaves_the_stale_ask_leading() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    write_ask(&alpha, "az-a5k051", "beta", "2026-08-17");
    let prime = at(&beta, &portfolio, &["prime", "--cat", "no-such-category"]);
    assert!(
        prime.contains("next \u{2192} alpha#az-a5k051 (21d, asked by alpha) Ask az-a5k051 of beta\n"),
        "{prime}"
    );
    assert!(!prime.contains("next \u{2192} bz-"), "no local task is in scope:\n{prime}");
}

/// A task of `repo` that `needs:` one thing, written as its file.
fn write_waiting(repo: &Path, id: &str, status: &str, needs: &str) {
    std::fs::write(
        repo.join(format!("docs/meshwork/{id}-waits.md")),
        format!(
            "---\nid: {id}\ntitle: Waits on {needs}\nstatus: {status}\nneeds: [{needs}]\n\
             created: 2026-09-01\n---\n\n## log\n- 2026-09-01 created\n"
        ),
    )
    .unwrap();
}

/// `--for <repo>` is the work this store owes that repo: what answers its
/// asks, and what its live tasks wait on.
#[test]
fn ready_scoped_to_focus_for_a_repo() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let add = |title: &str| first_line(&at(&beta, &portfolio, &["add", title, "--verify", "true"]));
    let owed = add("Owed to alpha");
    let was_owed = add("Was owed to alpha");
    add("Nobody waits on this");
    // A live alpha task waits on one of them; a finished one waited on another.
    write_waiting(&alpha, "az-w41t01", "open", &format!("beta#{owed}"));
    write_waiting(&alpha, "az-w41t02", "done", &format!("beta#{was_owed}"));
    // Alpha asks, and beta has a task that answers.
    write_ask(&alpha, "az-a5k060", "beta", "2026-09-01");
    let answer = file_answer(&beta, &portfolio, "alpha#az-a5k060");

    let ids_of = |out: &str| -> std::collections::BTreeSet<String> {
        out.lines()
            .filter(|l| l.starts_with("bz-"))
            .filter_map(|l| l.split_whitespace().next().map(str::to_string))
            .collect()
    };
    let ready = ids_of(&at(&beta, &portfolio, &["ready", "--all"])).len();
    let line = |flags: &str, inside: usize| {
        format!("scope: {flags} \u{2014} {inside} of {ready} ready ({} outside)", ready - inside)
    };
    let both = std::collections::BTreeSet::from([owed.clone(), answer.clone()]);

    let out = at(&beta, &portfolio, &["ready", "--for", "alpha"]);
    assert_eq!(out.lines().next(), Some(line("--for alpha", 2).as_str()), "{out}");
    assert_eq!(ids_of(&out), both, "the answer and what a live task waits on:\n{out}");

    // AND with the other flags.
    let out = at(&beta, &portfolio, &["ready", "--for", "alpha", "--under", &owed]);
    assert_eq!(ids_of(&out), std::collections::BTreeSet::from([owed.clone()]), "{out}");

    // `prime` reads the same scope.
    let prime = at(&beta, &portfolio, &["prime", "--for", "alpha"]);
    let at_line = line_at(&prime, &line("--for alpha", 2));
    let next = prime.lines().nth(at_line + 1).unwrap();
    assert!(
        next.starts_with("next \u{2192} bz-") && both.iter().any(|id| next.contains(id.as_str())),
        "{prime}"
    );
    let js = at(&beta, &portfolio, &["ready", "--json", "--for", "alpha"]);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["data"]["scope"]["for"], "alpha", "{v}");
    assert_eq!(v["data"]["total"], 2, "{v}");

    // A repo the registry holds and this machine does not: a scope, and
    // an empty one. A repo the registry does not hold: refused.
    let out = at(&beta, &portfolio, &["ready", "--for", "gamma"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], line("--for gamma", 0), "{out}");
    assert_eq!(lines[1], "nothing ready in this scope", "{out}");
    for verb in ["ready", "prime"] {
        let refused = meshwork(&beta)
            .env("MESHWORK_PORTFOLIO", &portfolio)
            .args([verb, "--for", "delta"])
            .assert()
            .failure();
        let err = stderr_of(&refused);
        assert!(err.contains("--for") && err.contains("delta"), "{err}");
    }

    // An alias the registry knows is the repo.
    let repos = portfolio.join("repos.toml");
    let text = std::fs::read_to_string(&repos).unwrap();
    assert!(text.contains("name = \"alpha\"\n"));
    std::fs::write(&repos, text.replace("name = \"alpha\"\n", "name = \"alpha\"\naliases = [\"alfa\"]\n"))
        .unwrap();
    let out = at(&beta, &portfolio, &["ready", "--for", "alfa"]);
    assert_eq!(out.lines().next(), Some(line("--for alfa", 2).as_str()), "{out}");
    assert_eq!(ids_of(&out), both, "{out}");

    // No registry: the name is taken as typed, and what answers that
    // repo's asks is all one store can see.
    let alone = stdout_of(&meshwork(&beta).args(["ready", "--for", "alpha"]).assert().success());
    assert_eq!(ids_of(&alone), std::collections::BTreeSet::from([answer]), "{alone}");
}

/// What a store owes others through their `needs` is written in their
/// files, so only the union sees it. With a registry, prime's `owed to
/// others` is the union's count — the one `portfolio q` reads off `pulse`
/// — and it counts the tasks `ready --for <repo>` keeps as waited on: one
/// set, read twice. A task two of their tasks wait on counts once, a need
/// of a finished task not at all, and a need written under this repo's
/// former name as any other. With no registry the count is this store's
/// own, which is none.
#[test]
fn owed_to_others_agrees_with_ready_for() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let repos = portfolio.join("repos.toml");
    let text = std::fs::read_to_string(&repos).unwrap();
    assert!(text.contains("name = \"beta\"\n"));
    std::fs::write(&repos, text.replace("name = \"beta\"\n", "name = \"beta\"\naliases = [\"bravo\"]\n"))
        .unwrap();
    let add = |title: &str| first_line(&at(&beta, &portfolio, &["add", title, "--verify", "true"]));
    let owed = add("Owed to alpha");
    let twice = add("Owed to alpha twice over");
    let renamed = add("Owed to alpha under the old name");
    let was_owed = add("Was owed to alpha");
    add("Nobody waits on this");
    write_waiting(&alpha, "az-w41t01", "open", &format!("beta#{owed}"));
    write_waiting(&alpha, "az-w41t02", "open", &format!("beta#{twice}"));
    write_waiting(&alpha, "az-w41t03", "blocked", &format!("beta#{twice}"));
    write_waiting(&alpha, "az-w41t04", "open", &format!("bravo#{renamed}"));
    write_waiting(&alpha, "az-w41t05", "done", &format!("beta#{was_owed}"));
    let waited_on = std::collections::BTreeSet::from([owed, twice, renamed]);

    let owed_foreign = |args: &[&str], path: &[&str]| -> serde_json::Value {
        let v: serde_json::Value = serde_json::from_str(&at(&beta, &portfolio, args)).unwrap();
        path.iter().fold(&v, |v, key| &v[*key]).clone()
    };
    let union = owed_foreign(
        &["portfolio", "q", "SELECT owed_foreign FROM pulse WHERE repo = 'beta'", "--json"],
        &["data", "rows"],
    );
    assert_eq!(union, serde_json::json!([[3]]), "the union's count");
    let prime = owed_foreign(&["prime", "--json"], &["data", "pulse", "owed_foreign"]);
    assert_eq!(prime, 3, "prime reads the union's count");
    let text = at(&beta, &portfolio, &["prime"]);
    let graph = text.lines().find(|l| l.starts_with("- graph:")).unwrap_or_else(|| panic!("{text}"));
    assert!(graph.contains("owed to others 3"), "{graph}");

    let listed: std::collections::BTreeSet<String> = at(&beta, &portfolio, &["ready", "--all", "--for", "alpha"])
        .lines()
        .filter(|l| l.starts_with("bz-"))
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect();
    assert_eq!(listed, waited_on, "ready --for keeps the tasks the count counts");

    // One store sees no other store's needs.
    let alone = stdout_of(&meshwork(&beta).env("MESHWORK_TODAY", "2026-09-07").args(["prime", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&alone).unwrap();
    assert_eq!(v["data"]["pulse"]["owed_foreign"], 0, "{alone}");
}
