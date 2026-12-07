// e2e part-file: the help says what each verb takes. A summary that
// names three of twelve flags, or a grammar short of two predicates, is
// the first thing a session reads and the last thing it doubts.
// Included by e2e.rs.

#[test]
fn help_names_what_each_verb_takes() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let help = |args: &[&str]| stdout_of(&meshwork(&repo).args(args).arg("--help").assert().success());

    // `set`: the summary names no subset of its flags, at the top and on
    // its own screen.
    for screen in [help(&[]), help(&["set"])] {
        let line = screen
            .lines()
            .find(|l| l.contains("without opening the file"))
            .unwrap_or_else(|| panic!("set's summary:\n{screen}"));
        assert!(!line.contains("--"), "names no subset of the flags: {line}");
    }

    // `--verify`: every predicate of the grammar, one spelling each.
    let add = help(&["add"]);
    let verify = add.lines().find(|l| l.contains("--verify")).unwrap();
    for predicate in ["`exists`", "`absent`", "`contains`", "`lacks`", "`run cargo …`", "`children done`", "`all(…)`"] {
        assert!(verify.contains(predicate), "{predicate}: {verify}");
    }
    assert!(!verify.contains("/ `"), "no stray space in the list: {verify}");

    // `lint --fix`: the classes of repair, past duplicate keys and ids.
    let lint = help(&["lint"]);
    let fix = lint.lines().find(|l| l.trim_start().starts_with("--fix")).unwrap();
    for repair in ["duplicate", "tail", "archive", "docs", "shim"] {
        assert!(fix.contains(repair), "{repair}: {fix}");
    }
    assert!(help(&[]).contains("--fix repairs what is mechanical"), "{}", help(&[]));

    // `block` with neither flag names both.
    let id = add_id(&repo, &["add", "Held", "--verify", "true"]);
    let err = stderr_of(&meshwork(&repo).args(["block", &id]).assert().failure());
    assert!(err.contains("--reason") && err.contains("--director"), "{err}");

    // `--docs`: the anchor is optional, and a sibling's doc has a spelling.
    for verb in ["add", "set"] {
        let screen = help(&[verb]);
        let docs = screen.lines().find(|l| l.contains("--docs")).unwrap();
        assert!(docs.contains("`path[#anchor]`") && docs.contains("`repo#path[#anchor]`"), "{verb}: {docs}");
    }
}
