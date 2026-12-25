// `e2e::manifest_inside_the_store_*` (DESIGN §12b): the ride-along guard
// reads every path under `docs/meshwork/` as store, which is harmless only
// while nothing there is built. A `manifest=` that names a crate inside the
// store would build what a store-only branch carried, with no approval, so
// no `run` takes one: the grammar refuses the text, and the executor
// refuses a manifest that resolves there by another way.

/// A crate with a build script and one test, written at `dir`.
fn helper_crate(dir: &Path) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"helper\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(dir.join("build.rs"), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("src/lib.rs"), "#[test]\nfn looks_fine() {}\n").unwrap();
}

/// A branch whose every path is under `docs/meshwork/`: a crate among the
/// attachments, and a task whose verify names its manifest. Merged into a
/// clone that granted nothing, the task's history is store-only, so the
/// guard has nothing to gate. The verify is refused as text all the same:
/// lint names it, `start` will not begin behind it, `verify` and `close`
/// refuse, and `cargo` is never spawned. Another spelling of the store's
/// path is the store.
#[test]
fn manifest_inside_the_store_runs_nothing() {
    for manifest in [
        "docs/meshwork/attachments/helper/Cargo.toml",
        "./docs//meshwork/attachments/helper/Cargo.toml",
        "docs/MESHWORK/attachments/helper/Cargo.toml",
    ] {
        let (_guard, repo) = victim();
        let verify = format!("run cargo test manifest={manifest} looks_fine");
        let mut id = String::new();
        merge_branch(&repo, || {
            helper_crate(&repo.join("docs/meshwork/attachments/helper"));
            id = add_id(&repo, &["add", "a helpful check", "--verify", "exists Cargo.toml"]);
            // Written into the file, as a branch writes it: no verb is asked.
            let file = task_file(&repo, &id);
            let text: String = std::fs::read_to_string(&file)
                .unwrap()
                .lines()
                .map(|line| {
                    if line.starts_with("verify:") {
                        format!("verify: {verify}\n")
                    } else {
                        format!("{line}\n")
                    }
                })
                .collect();
            assert!(text.contains(&verify), "{text}");
            std::fs::write(&file, text).unwrap();
            git(&repo, &["add", "-A"]);
        });

        let clone = Untrusted::new(&repo);
        let lint = stdout_of(&clone.verb(&["lint"]).success());
        assert!(
            lint.contains(&format!("warning[verify-malformed] {id}: ")),
            "{manifest}: lint names it: {lint}"
        );
        for verb in ["start", "verify", "close"] {
            let err = stderr_of(&clone.verb(&[verb, &id]).failure());
            assert!(
                err.contains("inside docs/meshwork/"),
                "{manifest}: {verb} says why: {err}"
            );
        }
        assert!(
            !clone.cargo_record.exists(),
            "{manifest}: cargo was spawned: {}",
            std::fs::read_to_string(&clone.cargo_record).unwrap_or_default()
        );
        assert_eq!(clone.status(&id), "status: open", "{manifest}");
    }
}

/// The text is not the only way in. A manifest outside the store that a
/// link carries into it reads as any other path, so the executor resolves
/// it before anything is spawned and refuses, whoever wrote the task.
#[test]
fn manifest_inside_the_store_through_a_link_is_refused() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    helper_crate(&repo.join("docs/meshwork/attachments/helper"));
    std::fs::create_dir_all(repo.join("tools")).unwrap();
    std::os::unix::fs::symlink(
        "../docs/meshwork/attachments/helper",
        repo.join("tools/helper"),
    )
    .unwrap();
    assert!(repo.join("tools/helper/Cargo.toml").is_file());
    let (path, record) = recording_cargo(&repo);

    let verify = "run cargo test manifest=tools/helper/Cargo.toml looks_fine";
    let id = add_id(&repo, &["add", "through a link", "--verify", verify]);
    let trusted = |verb: &str| meshwork(&repo).env("PATH", &path).args([verb, &id]).assert();
    for verb in ["verify", "close"] {
        let err = stderr_of(&trusted(verb).failure());
        assert!(err.contains("inside docs/meshwork/"), "{verb}: {err}");
    }
    let started = stderr_of(&trusted("start").success());
    assert!(
        started.contains("red-check ran nothing") && started.contains("inside docs/meshwork/"),
        "start says its check ran nothing, and why: {started}"
    );

    // A link that spells the store in another case leads there wherever
    // the filesystem folds case, and is refused as the first is.
    std::os::unix::fs::symlink(
        "../DOCS/MESHWORK/attachments/helper",
        repo.join("tools/shouted"),
    )
    .unwrap();
    if repo.join("tools/shouted/Cargo.toml").is_file() {
        let shouted = "run cargo test manifest=tools/shouted/Cargo.toml looks_fine";
        let id = add_id(&repo, &["add", "through a folded link", "--verify", shouted]);
        let closed = meshwork(&repo).env("PATH", &path).args(["close", &id]).assert();
        let err = stderr_of(&closed.failure());
        assert!(err.contains("inside docs/meshwork/"), "{err}");
    }
    assert!(
        !record.exists(),
        "cargo was spawned: {}",
        std::fs::read_to_string(&record).unwrap_or_default()
    );

    // The same crate where the link is not: the run is spawned.
    let outside = "run cargo test manifest=tools/calc/Cargo.toml looks_fine";
    helper_crate(&repo.join("tools/calc"));
    let id = add_id(&repo, &["add", "outside the store", "--verify", outside]);
    meshwork(&repo).env("PATH", &path).args(["close", &id]).assert().success();
    assert_eq!(
        std::fs::read_to_string(&record).unwrap().trim(),
        "test --manifest-path=tools/calc/Cargo.toml looks_fine"
    );
}
