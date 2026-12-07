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
