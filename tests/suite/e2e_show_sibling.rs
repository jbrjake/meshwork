// e2e part-file: `show` on a task another registered repo holds. Given
// `repo#id`, or a bare id whose prefix is a sibling's, it reads the task
// from that repo's store through the registry and prints the view the
// sibling's own `show` prints, under one line naming where it was read
// from. It is a pure read: no byte of either repo changes. include!d from
// e2e.rs so test paths stay flat (`e2e::show_sibling_task_through_registry`).

/// Every file under `dir` outside `.git`, by relative path, with its bytes.
fn show_sibling_tree(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// A verb run in `repo`, with the registry at `portfolio` when one is given.
fn show_sibling_run(repo: &Path, portfolio: Option<&Path>, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = meshwork(repo);
    if let Some(portfolio) = portfolio {
        cmd.env("MESHWORK_PORTFOLIO", portfolio);
    }
    cmd.env("MESHWORK_TODAY", "2026-09-07").args(args).assert()
}

/// What follows the first line of `out`.
fn show_sibling_body(out: &str) -> &str {
    out.split_once('\n').map_or("", |(_, rest)| rest)
}

/// From beta, a task of alpha's shows by either spelling: one line naming
/// alpha and its checkout, then exactly what alpha's own `show` prints,
/// `--docs` excerpts and `--json` data included. Neither repo is written
/// to. A sibling's id that does not exist says which store was read; an id
/// no registered store owns, a registered repo with no checkout, and any
/// sibling id without a registry are today's plain "not found". Verbs that
/// write still refuse a sibling's id.
#[test]
fn show_sibling_task_through_registry() {
    let (dir, portfolio) = portfolio_fixture();
    let alpha = dir.path().join("alpha");
    let beta = dir.path().join("beta");
    let before = (show_sibling_tree(&alpha), show_sibling_tree(&beta));
    let from = |repo: &Path, args: &[&str]| {
        stdout_of(&show_sibling_run(repo, Some(&portfolio), args).success())
    };

    let at_home = from(&alpha, &["show", "az-x9b2"]);
    assert!(at_home.starts_with("az-x9b2 \u{2014} "), "{at_home}");
    for id in ["az-x9b2", "alpha#az-x9b2"] {
        let out = from(&beta, &["show", id]);
        let first = out.lines().next().unwrap_or_default();
        assert!(
            first.starts_with("read from alpha at ") && first.contains(&alpha.display().to_string()),
            "{id}: the first line names the repo and its checkout: {first}"
        );
        assert_eq!(show_sibling_body(&out), at_home, "{id}: the view alpha's own show prints");
    }

    // Linked docs resolve in the sibling's tree, not this one's.
    let at_home = from(&alpha, &["show", "az-d0c5", "--docs"]);
    assert!(at_home.contains("\u{2500}\u{2500} docs/design.md#\u{a7}-budget-path\n"), "{at_home}");
    let out = from(&beta, &["show", "az-d0c5", "--docs"]);
    assert_eq!(show_sibling_body(&out), at_home);

    // --json: alpha's data, plus where it was read from.
    let parse = |text: String| serde_json::from_str::<serde_json::Value>(&text).unwrap();
    let home = parse(from(&alpha, &["show", "az-x9b2", "--json"]));
    let away = parse(from(&beta, &["show", "alpha#az-x9b2", "--json"]));
    assert_eq!(home["data"]["repo"], "alpha", "{home}");
    assert!(home["data"]["read_from"].is_null(), "{home}");
    assert_eq!(away["data"]["read_from"], alpha.display().to_string(), "{away}");
    let mut same = away["data"].clone();
    same["read_from"] = serde_json::Value::Null;
    assert_eq!(same, home["data"]);

    // This repo's own task under its own name is simply local.
    let out = from(&beta, &["show", "beta#bz-c0r3"]);
    assert!(out.starts_with("bz-c0r3 \u{2014} "), "{out}");

    assert!(
        (show_sibling_tree(&alpha), show_sibling_tree(&beta)) == before,
        "show wrote to a store"
    );

    // A sibling's prefix on an id it does not hold: which store was read.
    let err = stderr_of(&show_sibling_run(&beta, Some(&portfolio), &["show", "az-n0pe"]).failure());
    assert!(err.contains("az-n0pe not found in alpha"), "{err}");
    // Nobody's prefix, and a registered repo with no checkout: plain.
    for id in ["qq-1234", "gamma#gz-1234", "nowhere#zz-1"] {
        let err = stderr_of(&show_sibling_run(&beta, Some(&portfolio), &["show", id]).failure());
        assert!(err.contains(&format!("{id} not found in ")) && !err.contains("alpha"), "{id}: {err}");
    }
    // No registry: nothing is invented.
    let err = stderr_of(&show_sibling_run(&beta, None, &["show", "az-x9b2"]).failure());
    assert!(err.contains("az-x9b2 not found in ") && !err.contains("alpha"), "{err}");

    // Reading is all it does: a verb that writes still refuses the id.
    for args in [&["comment", "az-x9b2", "--as", "jon", "hello"][..], &["start", "alpha#az-x9b2"][..]] {
        show_sibling_run(&beta, Some(&portfolio), args).failure();
    }
    assert!(
        (show_sibling_tree(&alpha), show_sibling_tree(&beta)) == before,
        "a refused write left something behind"
    );
}
