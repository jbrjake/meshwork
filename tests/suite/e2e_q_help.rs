// e2e part-file: what `q --help` and q's refusals say about the tables
// and views is true of them. Included by e2e.rs.

const VIEW_NAMES: &[&str] = &[
    "clock", "events", "spans", "facts", "graph", "asks", "mentions", "lineage", "attention",
    "sessions", "flow", "hazard", "pulse", "upstream",
];

#[test]
fn q_help_and_hints_hold() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    add_id(&repo, &["add", "A task", "--verify", "true", "--cat", "core/x"]);
    let q = |sql: &str| meshwork(&repo).args(["q", sql]).assert();
    let help = stdout_of(&meshwork(&repo).args(["q", "--help"]).assert().success());

    // A reached-for name answers on its own. Beside `*` it cannot, and
    // both the help and the refusal say so, with what to write instead.
    assert!(stdout_of(&q("SELECT cat FROM tasks").success()).contains("core/x"));
    let err = stderr_of(&q("SELECT *, cat FROM tasks").failure());
    assert!(err.contains("beside `*`") && err.contains("category AS cat"), "{err}");
    assert!(!err.contains("No field named cat"), "the name exists: {err}");
    assert!(help.contains("never beside `*`"), "{help}");

    // The `repo` hint names the views that carry no such column, and no
    // other: every view it does not name answers `repo`.
    let err = stderr_of(&q("SELECT repo FROM labels").failure());
    let hint = err.lines().find(|l| l.contains("repo is a column")).unwrap_or_else(|| panic!("{err}"));
    for view in VIEW_NAMES {
        let has = q(&format!("SELECT repo FROM {view} LIMIT 0")).try_success().is_ok();
        let excepted = hint.split("but").nth(1).is_some_and(|rest| {
            rest.split(';').next().unwrap().split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == *view)
        });
        assert_eq!(has, !excepted, "{view}: has repo = {has}; the hint: {hint}");
    }

    // Text cells are strings; JSON cells keep their types, and the help
    // says which is which.
    let out = stdout_of(&meshwork(&repo).args(["q", "SELECT 7 AS n, github FROM tasks", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["data"]["rows"][0], serde_json::json!([7, null]), "{out}");
    assert!(!help.contains("Rows are strings"), "{help}");
    assert!(help.contains("In text") && help.contains("keep their types"), "{help}");
}

/// `SIMILAR TO` is a regex here, matched anywhere in the text, so the
/// standard's wildcards are literal characters and a pattern written with
/// them finds nothing. The query runs as the engine reads it, and stderr
/// says how that was: in text and in `--json`, in `q` and in `portfolio
/// q`, under `NOT` and inside a subquery. A pattern that is a regex, and
/// the two words inside a string, say nothing.
#[test]
fn q_similar_to_with_the_standard_wildcards_says_how_it_was_read() {
    let (_g, repo, [umbrella, ..]) = names_store();
    let run = |args: &[&str]| {
        let assert = meshwork(&repo).arg("q").args(args).assert().success();
        (stdout_of(&assert), stderr_of(&assert))
    };
    let said = |err: &str, pattern: &str| {
        let note = err.lines().find(|l| l.contains("SIMILAR TO")).unwrap_or_else(|| panic!("no note: {err:?}"));
        assert!(note.starts_with("note: "), "{note}");
        assert!(note.contains(&format!("'{pattern}'")), "the pattern is quoted: {note}");
        assert!(note.contains("regex") && note.contains("LIKE") && note.contains('~'), "{note}");
    };

    let (out, err) = run(&["SELECT id FROM tasks WHERE title SIMILAR TO '%mbrell%'"]);
    assert_eq!(out, "id\n(0 rows)\n", "the rows are the engine's");
    said(&err, "%mbrell%");
    assert_eq!(err.lines().filter(|l| l.contains("SIMILAR TO")).count(), 1, "{err}");

    let (out, err) = run(&["SELECT id FROM tasks WHERE title SIMILAR TO '%mbrell%'", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).expect("stdout stays one JSON document");
    assert_eq!(v["data"]["rows"], serde_json::json!([]), "{out}");
    said(&err, "%mbrell%");

    // `_` alone is said only where nothing in the pattern is a regex's.
    said(&run(&["SELECT id FROM tasks WHERE title SIMILAR TO 'Umbrell_'"]).1, "Umbrell_");
    said(&run(&["SELECT id FROM tasks WHERE title NOT SIMILAR TO '%mbrell%'"]).1, "%mbrell%");
    let nested = "SELECT id FROM tasks WHERE id IN \
                  (SELECT id FROM tasks WHERE title SIMILAR TO '%mbrell%')";
    said(&run(&[nested]).1, "%mbrell%");

    for quiet in [
        "SELECT id FROM tasks WHERE title SIMILAR TO '.*mbrell.*'",
        "SELECT id FROM tasks WHERE title SIMILAR TO 'mbrell'",
        "SELECT id FROM tasks WHERE title SIMILAR TO '(Umbrella|a_b)'",
        "SELECT id FROM tasks WHERE title LIKE '%mbrell%'",
        "SELECT id FROM tasks WHERE title = 'x SIMILAR TO %y%'",
    ] {
        let (_, err) = run(&[quiet]);
        assert!(!err.contains("SIMILAR TO"), "{quiet}: {err}");
    }
    let (out, _) = run(&["SELECT id FROM tasks WHERE title SIMILAR TO '.*mbrell.*'"]);
    assert_eq!(out, format!("id\n{umbrella}\n(1 rows)\n"));

    let (dir, portfolio) = portfolio_fixture();
    let assert = meshwork(dir.path())
        .env("MESHWORK_PORTFOLIO", &portfolio)
        .args(["portfolio", "q", "SELECT id FROM tasks WHERE title SIMILAR TO '%door%'"])
        .assert()
        .success();
    said(&stderr_of(&assert), "%door%");
}

/// A recursive CTE's column list names its columns for the query after it.
/// Inside the CTE's own recursive arm they keep the first arm's names, so a
/// listed name read there is refused. The refusal says where the list
/// holds, what the arm calls the column, and what to write in the first arm
/// so the two agree: for a qualified name, a bare one, an alias of the CTE,
/// the second of two columns, and in `portfolio q`. Each way it names runs.
/// A refusal for any other name says nothing of it.
#[test]
fn q_recursive_cte_column_list_is_read_on_the_refusal() {
    let (_g, repo, [umbrella, child, _]) = names_store();
    let tree = |list: &str, seed: &str, arm: &str, from: &str, on: &str, after: &str| {
        format!(
            "WITH RECURSIVE tree{list} AS (SELECT {seed} FROM tasks WHERE id = '{umbrella}' \
             UNION ALL SELECT {arm} FROM edges e JOIN {from} ON e.dst_gid = {on} \
             WHERE e.kind = 'parent') {after}"
        )
    };
    let refused = |sql: &str| stderr_of(&meshwork(&repo).args(["q", sql]).assert().failure());
    let said = |err: &str, listed: &str, inside: &str| {
        let line = err.lines().find(|l| l.contains("recursive arm")).unwrap_or_else(|| panic!("no line: {err}"));
        assert!(line.contains(&format!("{listed} is {inside} there")), "{line}");
        assert!(line.contains(&format!("AS {listed}")) && line.contains("first arm"), "{line}");
        assert!(line.contains("after the CTE"), "where the list holds: {line}");
        assert!(!line.contains("ignored"), "the list is not ignored: {line}");
    };

    let all = "SELECT * FROM tree";
    said(&refused(&tree("(g)", "gid", "e.src_gid", "tree", "tree.g", all)), "g", "tree.gid");
    said(&refused(&tree("(g)", "gid", "e.src_gid", "tree", "g", all)), "g", "tree.gid");
    said(&refused(&tree("(g)", "gid", "e.src_gid", "tree t", "t.g", all)), "g", "t.gid");
    let err = refused(&tree("(g, depth)", "gid, 0", "e.src_gid, tree.depth + 1", "tree", "tree.gid", all));
    said(&err, "depth", "tree.\"Int64(0)\"");
    let nested = format!("SELECT id FROM tasks WHERE gid IN ({})", tree("(g)", "gid", "e.src_gid", "tree", "tree.g", "SELECT g FROM tree"));
    said(&refused(&nested), "g", "tree.gid");

    // What the line says is so: the arm's name runs, and so does the listed
    // name once the first arm carries it.
    let rows = format!("g\nwork#{umbrella}\nwork#{child}\n(2 rows)\n");
    let by_seed_name = tree("(g)", "gid", "e.src_gid", "tree", "tree.gid", "SELECT g FROM tree ORDER BY g");
    let by_alias = tree("(g)", "gid AS g", "e.src_gid", "tree", "tree.g", "SELECT g FROM tree ORDER BY g");
    let mut expected: Vec<&str> = rows.lines().collect();
    expected[1..3].sort_unstable();
    for sql in [&by_seed_name, &by_alias] {
        assert_eq!(q_text(&repo, sql).lines().collect::<Vec<_>>(), expected, "{sql}");
    }

    // Another name refused, no list, a listed name asked of another table,
    // and a CTE that does not recurse, named for the table its body reads:
    // the engine's refusal is the whole of it.
    for quiet in [
        tree("(g)", "gid", "e.nope", "tree", "tree.gid", all),
        tree("", "gid", "e.src_gid", "tree", "tree.g", all),
        tree("(g)", "gid", "e.src_gid", "tree", "tree.gid", "SELECT g FROM tasks"),
        "WITH tasks(g) AS (SELECT gid FROM tasks WHERE tasks.g = 'x') SELECT g FROM tasks".to_string(),
    ] {
        let err = refused(&quiet);
        assert!(!err.contains("recursive arm"), "{quiet}: {err}");
    }

    let (dir, portfolio) = portfolio_fixture();
    let assert = meshwork(dir.path())
        .env("MESHWORK_PORTFOLIO", &portfolio)
        .args(["portfolio", "q", &tree("(g)", "gid", "e.src_gid", "tree", "tree.g", all)])
        .assert()
        .failure();
    said(&stderr_of(&assert), "g", "tree.gid");
}
