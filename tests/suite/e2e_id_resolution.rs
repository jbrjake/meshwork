// e2e part-file: what an id argument resolves to — the task whose id it
// is, whole, and nothing else. Included by e2e.rs.

/// The store's alias alone, and an id with part of its slug after it, are
/// not ids: every verb says not found and no file changes. Before, the
/// alias matched every task file and the first by name was taken.
#[test]
fn bare_alias_is_not_an_id() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let first = add_task(&repo, "First task");
    let second = add_task(&repo, "Second task");
    let alias = first.split('-').next().unwrap().to_string();
    let slugged = format!("{first}-first");
    let snapshot = || -> Vec<(String, String)> {
        crate::common::file_inventory(&repo.join("docs/meshwork"))
            .into_iter()
            .map(|rel| {
                let text = std::fs::read_to_string(repo.join("docs/meshwork").join(&rel))
                    .unwrap_or_default();
                (rel, text)
            })
            .collect()
    };
    let before = snapshot();

    for not_an_id in [alias.as_str(), slugged.as_str()] {
        let calls: [&[&str]; 9] = [
            &["drop", not_an_id, "--reason", "typo"],
            &["comment", not_an_id, "a note"],
            &["set", not_an_id, "--seq", "10"],
            &["start", not_an_id],
            &["close", not_an_id],
            &["block", not_an_id, "--reason", "stuck"],
            &["show", not_an_id],
            &["dep", "add", not_an_id, &second],
            &["dep", "add", &second, not_an_id],
        ];
        for call in calls {
            let err = stderr_of(&meshwork(&repo).args(call).assert().failure());
            assert!(err.contains("not found"), "{call:?}: {err}");
        }
    }
    assert_eq!(snapshot(), before, "no verb wrote to a task it was not given");

    // The whole id resolves as it always did, loose and archived.
    meshwork(&repo).args(["comment", &first, "a note"]).assert().success();
    meshwork(&repo).args(["drop", &first]).assert().success();
    meshwork(&repo).args(["show", &first]).assert().success();
    for call in [["show", alias.as_str()], ["reopen", alias.as_str()]] {
        meshwork(&repo).args(call).assert().failure();
    }
}
