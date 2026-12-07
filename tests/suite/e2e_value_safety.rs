// e2e part-file: a value a flag takes never leaves the file unparseable.
// One that carries YAML's own syntax is quoted where it is written, and a
// file that would not parse is refused, never reported as success.
// Included by e2e.rs.

/// `lint` reads every file: no parse error, and the store's tasks all load.
fn parses_clean(repo: &Path, after: &str) {
    let lint = stdout_of(&meshwork(repo).arg("lint").assert().success());
    assert!(!lint.contains("[parse]") && lint.contains("0 error(s)"), "after {after}:\n{lint}");
}

#[test]
fn add_refuses_a_value_that_breaks_the_file() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let native = "exists docs/meshwork/config.toml";

    // Each value is one a flag took raw and the parser then refused.
    let hostile: &[&[&str]] = &[
        &["--docs", "a: b"],
        &["--docs", "[x]"],
        &["--docs", "notes.md #frag"],
        &["--label", "a]b"],
        &["--label", "a}b"],
        &["--needs", "other#x]y"],
        &["--relates", "other#x]y"],
    ];
    for flags in hostile {
        let mut args = vec!["add", "Hostile value", "--verify", native];
        args.extend_from_slice(flags);
        let id = add_id(&repo, &args);
        parses_clean(&repo, &format!("add {flags:?}"));
        let shown = stdout_of(&meshwork(&repo).args(["show", &id, "--json"]).assert().success());
        assert!(shown.contains(&flags[1].replace('"', "\\\"")), "{flags:?} reads back whole:\n{shown}");
    }

    let id = add_id(&repo, &["add", "Edited later", "--verify", native]);
    for flags in [&["--docs", "a: b"][..], &["--docs", "[x]"][..], &["--label", "a]b"][..], &["--relates", "other#x]y"][..]] {
        let mut args = vec!["set", id.as_str()];
        args.extend_from_slice(flags);
        meshwork(&repo).args(&args).assert().success();
        parses_clean(&repo, &format!("set {flags:?}"));
    }
    let shown = stdout_of(&meshwork(&repo).args(["show", &id, "--json"]).assert().success());
    for value in ["a: b", "[x]", "a]b", "other#x]y"] {
        assert!(shown.contains(value), "{value} reads back whole:\n{shown}");
    }
    // A quoted item is still an item: it is replaced and removed by name.
    meshwork(&repo).args(["set", &id, "--docs", "a: b", "c: d"]).assert().success();
    meshwork(&repo).args(["set", &id, "--unlabel", "a]b"]).assert().success();
    parses_clean(&repo, "replacing and removing quoted items");
    let text = std::fs::read_to_string(task_file(&repo, &id)).unwrap();
    assert!(text.contains("c: d") && !text.contains("a: b") && !text.contains("a]b"), "{text}");
}

/// A batch body that names the log section's heading in prose or inside
/// a fence still gets its log section and its created entry; only a
/// heading line of its own stands for one.
#[test]
fn add_batch_keeps_the_log_when_the_body_names_its_heading() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let batch = "---\ntitle: Prose names the heading\nverify: exists docs/meshwork/config.toml\n---\n\
                 The entry goes under `## log`, never above it.\n\n```\n## log\n- not this one\n```\n\
                 ---\ntitle: Carries its own\nverify: exists docs/meshwork/config.toml\n---\n\
                 Body.\n\n## log\n- 2026-01-01 created by hand\n";
    meshwork(&repo).args(["add", "--batch", "-"]).write_stdin(batch).assert().success();
    let written = |slug: &str| {
        let entry = std::fs::read_dir(repo.join("docs/meshwork"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.to_string_lossy().contains(slug))
            .unwrap_or_else(|| panic!("no task file for {slug}"));
        std::fs::read_to_string(entry).unwrap()
    };
    let first = written("prose-names-the-heading");
    let tail = first.rsplit("```\n").next().unwrap();
    assert!(tail.contains("\n## log\n- ") && tail.contains(" created\n"), "{first}");
    let second = written("carries-its-own");
    assert_eq!(second.matches("## log").count(), 1, "{second}");
    assert!(second.contains("created by hand"), "{second}");
    parses_clean(&repo, "the batch");
}
