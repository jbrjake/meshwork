// `lint::` part-file (include!d from lint.rs): `verify-no-runner`, the
// tasks this clone cannot close (MW-E7). Kept apart so lint.rs stays
// under the line cap.

/// MW-E7: lint reports a live task whose `run` asks for a platform no
/// runner of this clone is, naming the need and what the clone has. A
/// `run` that asks for nothing, one the machine satisfies, and a task that
/// is done are quiet; so is the same task once the clone names a runner
/// that satisfies it. A clone's file that is not whole is reported once,
/// by its path, since it refuses every `run`.
#[test]
fn verify_no_runner() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let mw = root.join("docs/meshwork");
    std::fs::create_dir_all(mw.join(".cache")).unwrap();
    std::fs::write(mw.join("config.toml"), "alias = \"zz\"\n").unwrap();
    // The clone's runners are read where git can say it tracks none of them.
    crate::common::git(&root, &["init", "-q"]);
    let mine = meshwork::runner::here().description.platform;
    let cases = [
        ("zz-nr00001", "open", "run on=windows cargo test a::".to_string(), true),
        ("zz-nr00002", "doing", "all(exists a.md, run on=windows-any-11+ cargo test a::)".to_string(), true),
        ("zz-nr00003", "blocked", "run on=windows-x86_64 cargo build".to_string(), true),
        ("zz-nr00004", "done", "run on=windows cargo test a::".to_string(), false),
        ("zz-nr00005", "open", "run cargo test a::".to_string(), false),
        ("zz-nr00006", "open", format!("run on={mine} cargo test a::"), false),
        ("zz-nr00007", "open", "exists a.md".to_string(), false),
    ];
    for (id, status, verify, _) in &cases {
        std::fs::write(
            mw.join(format!("{id}-t.md")),
            format!("---\nid: {id}\ntitle: {id}\nstatus: {status}\nverify: \"{verify}\"\n---\n"),
        )
        .unwrap();
    }
    let lint = || lint_store(&load_repo(&root).unwrap());

    let f = lint();
    for (id, status, verify, loud) in &cases {
        assert_eq!(
            has(&f, Severity::Warning, "verify-no-runner", id),
            *loud,
            "{id} ({status}, `{verify}`): {f:?}"
        );
    }
    let said = f
        .iter()
        .find(|x| x.code == "verify-no-runner" && x.subject == "zz-nr00001")
        .map(|x| x.message.clone())
        .unwrap();
    assert!(said.contains("on=windows") && said.contains("here ("), "{said}");
    assert!(said.contains("cannot close"), "{said}");

    // The clone names a Windows box: the three tasks can close here.
    let runners = mw.join(".cache/runners.toml");
    std::fs::write(
        &runners,
        "[[runner]]\nname = \"whiskey\"\nplatform = \"windows\"\narch = \"x86_64\"\n\
         version = \"11\"\ncommand = [\"reach-whiskey\"]\n",
    )
    .unwrap();
    let f = lint();
    assert!(
        !f.iter().any(|x| x.code == "verify-no-runner"),
        "a runner satisfies them now: {f:?}"
    );

    // A file that is not whole refuses every run, and is said once.
    std::fs::write(&runners, "[[runner]]\nname = \"whiskey\"\nhost = \"w\"\n").unwrap();
    let f = lint();
    let broken: Vec<_> = f.iter().filter(|x| x.code == "verify-no-runner").collect();
    assert_eq!(broken.len(), 1, "{f:?}");
    assert_eq!(broken[0].subject, "docs/meshwork/.cache/runners.toml");
    assert!(broken[0].message.contains("host"), "{}", broken[0].message);
    assert!(!broken[0].message.contains('\n'), "one line: {}", broken[0].message);
}
