// e2e part-file: `set --docs` over the two shapes a task file writes its
// links in — a block list (`docs:` then `  - link` lines) and a flow list
// (`docs: [a, b]`). An edit leaves a file that parses, in the shape it
// found, and never the same link twice. include!d from e2e.rs so test
// paths stay flat (`e2e::set_docs_never_duplicates_a_link`).

/// A task filed with `links`, its `docs:` rewritten as a flow list holding
/// `flow` when one is given. Returns the id and the file's path.
fn set_docs_task(repo: &Path, links: &[&str], flow: Option<&str>) -> (String, std::path::PathBuf) {
    let mut args = vec!["add", "Linked", "--verify", "true"];
    for link in links {
        args.extend(["--docs", link]);
    }
    let id = add_id(repo, &args);
    let path = task_file(repo, &id);
    if let Some(flow) = flow {
        let text = std::fs::read_to_string(&path).unwrap();
        let block: String = std::iter::once("docs:\n".to_string())
            .chain(links.iter().map(|l| format!("  - {l}\n")))
            .collect();
        assert!(text.contains(&block), "add writes the block list: {text}");
        std::fs::write(&path, text.replace(&block, &format!("docs: {flow}\n"))).unwrap();
    }
    (id, path)
}

/// The links the binary reads from the task, through `show --json`: the
/// file parses, and this is what it holds.
fn set_docs_links(repo: &Path, id: &str) -> Vec<String> {
    let out = meshwork(repo).args(["show", id, "--json"]).assert().success();
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    assert_eq!(v["data"]["status"], "open", "the task still parses: {v}");
    v["data"]["docs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d.as_str().unwrap().to_string())
        .collect()
}

/// `set <id> --docs <args…>`, which must succeed; its stdout.
fn set_docs(repo: &Path, id: &str, args: &[&str]) -> String {
    let mut all = vec!["set", id];
    for group in args.split(|a| *a == "+") {
        all.push("--docs");
        all.extend(group);
    }
    stdout_of(&meshwork(repo).args(&all).assert().success())
}

/// A link the task already carries is never written a second time. A
/// replace onto one drops the old link and keeps the new one once; an
/// append of one, or a replace of a link by itself, changes no byte of the
/// file and says the link is already there. Both list shapes.
#[test]
fn set_docs_never_duplicates_a_link() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let (doors, design) = ("docs/DESIGN.md#doors", "docs/DESIGN.md#design");
    for flow in [None, Some("[docs/DESIGN.md#doors]")] {
        let (id, path) = set_docs_task(&repo, &[doors], flow);
        let out = set_docs(&repo, &id, &[design]);
        assert!(out.contains(&format!("{id} docs set")), "{out}");
        assert_eq!(set_docs_links(&repo, &id), [doors, design]);

        // Replace onto a link the task carries: the old one goes.
        let out = set_docs(&repo, &id, &[design, doors]);
        assert!(out.contains(&format!("{id} docs set")), "{out}");
        assert_eq!(set_docs_links(&repo, &id), [doors], "flow {flow:?}");
        let shown = stdout_of(&meshwork(&repo).args(["show", &id]).assert().success());
        assert_eq!(shown.matches("doc: ").count(), 1, "{shown}");

        // Append what it carries, or replace a link by itself: nothing moves.
        let before = std::fs::read_to_string(&path).unwrap();
        for args in [&[doors][..], &[doors, doors][..]] {
            let out = set_docs(&repo, &id, args);
            assert!(
                out.contains(&format!("{id} docs: {doors} is already linked")) && !out.contains("docs set"),
                "{args:?}: {out}"
            );
            assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "{args:?}");
        }

        // Twice in one call lands once, and the second is named.
        let out = set_docs(&repo, &id, &[design, "+", design]);
        assert!(out.contains("docs set") && out.contains(&format!("{design} is already linked")), "{out}");
        assert_eq!(set_docs_links(&repo, &id), [doors, design], "flow {flow:?}");
    }

    // --json names what was set and what was already there.
    let (id, _) = set_docs_task(&repo, &[doors], None);
    let out = meshwork(&repo).args(["set", &id, "--docs", doors, "--seq", "7", "--json"]).assert().success();
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    assert_eq!(v["data"]["set"], serde_json::json!(["seq"]), "{v}");
    assert_eq!(v["data"]["already_linked"], serde_json::json!([doors]), "{v}");
}

/// An append onto a flow list stays a flow list: a dash line under
/// `docs: [a]` is not YAML, and the task would no longer parse. Every flow
/// spelling takes the link — one item, none, items over two lines, an item
/// quoted because it holds a comma — and a block list still gains one line
/// with every other byte kept.
#[test]
fn set_docs_appends_onto_an_inline_list() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let (a, b, new) = ("a.md#x", "b.md#y", "c.md#z");

    let (id, path) = set_docs_task(&repo, &[a], Some("[a.md#x]"));
    let out = set_docs(&repo, &id, &[new]);
    assert!(out.contains(&format!("{id} docs set")), "{out}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\ndocs: [a.md#x, c.md#z]\n"), "{text}");
    assert_eq!(set_docs_links(&repo, &id), [a, new]);
    let lint = meshwork(&repo).arg("lint").assert().success();
    assert!(!stdout_of(&lint).contains("error[parse]"), "{}", stdout_of(&lint));

    for (flow, carried) in [
        ("[]", vec![]),
        ("[a.md#x,\n  b.md#y]", vec![a, b]),
        ("[\"a, b.md#x\", b.md#y]", vec!["a, b.md#x", b]),
    ] {
        let (id, _) = set_docs_task(&repo, &[a], Some(flow));
        assert_eq!(set_docs_links(&repo, &id), carried, "the fixture parses: {flow}");
        set_docs(&repo, &id, &[new]);
        let mut want = carried.clone();
        want.push(new);
        assert_eq!(set_docs_links(&repo, &id), want, "{flow}");
    }

    // A replace on a flow list keeps the quoted item whole.
    let (id, _) = set_docs_task(&repo, &[a], Some("[\"a, b.md#x\", b.md#y]"));
    set_docs(&repo, &id, &[b, new]);
    assert_eq!(set_docs_links(&repo, &id), ["a, b.md#x", new]);

    // The block list: one line more, the rest byte-for-byte.
    let (id, path) = set_docs_task(&repo, &[a, b], None);
    let before = std::fs::read_to_string(&path).unwrap();
    set_docs(&repo, &id, &[new]);
    let after = std::fs::read_to_string(&path).unwrap();
    assert_eq!(after, before.replace("  - b.md#y\n", "  - b.md#y\n  - c.md#z\n"));
    assert_eq!(set_docs_links(&repo, &id), [a, b, new]);
}
