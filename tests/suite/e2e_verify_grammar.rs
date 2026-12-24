// MW-N1 / MW-N3 at the close gate (director ruling 2026-09-20, R-E): the
// scoping tokens reach the spawned cargo as `--package=`/`--test=`, and `lacks`
// refuses a missing file instead of closing on it.

/// A stub cargo that records the argv it was spawned with and reports a
/// pass — the child's env is scrubbed, so the record path is baked in.
fn recording_cargo(dir: &Path) -> (String, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("stubbin");
    std::fs::create_dir_all(&bin).unwrap();
    let record = dir.join("argv.txt");
    let path = bin.join("cargo");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" > \"{}\"\necho \"test result: ok. 1 passed; 0 failed\"\nexit 0\n",
            record.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    (
        format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
        record,
    )
}

/// MW-N1: `close` spawns `cargo test --package=<crate> --test=<name> <filter>`
/// from the dash-free tokens; the task renders the predicate as written;
/// the dash spelling is refused at authoring, naming the token.
#[test]
fn close_run_scoped_argv() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let verify = "run cargo test package=work-core target=suite spill::";
    let id = add_id(&repo, &["add", "scoped", "--verify", verify]);
    let shown = stdout_of(&meshwork(&repo).args(["show", &id]).assert().success());
    assert!(shown.contains(&format!("verify: {verify}")), "{shown}");

    let (path, record) = recording_cargo(&repo);
    meshwork(&repo)
        .env("PATH", &path)
        .args(["close", &id])
        .assert()
        .success();
    let argv = std::fs::read_to_string(&record).unwrap();
    assert_eq!(argv.trim(), "test --package=work-core --test=suite spill::");

    let err = stderr_of(
        &meshwork(&repo)
            .args(["add", "dashed", "--verify", "run cargo test -p work-core"])
            .assert()
            .failure(),
    );
    assert!(err.contains("package="), "names the spelling: {err}");
}

/// MW-N3: a `lacks` whose file is missing refuses the close — absence of
/// the file is never absence of the pattern — and the task stays open.
#[test]
fn lacks_missing_path_refuses() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let id = add_id(&repo, &["add", "gone marker", "--verify", "lacks STATUS.md PENDING"]);
    let err = stderr_of(&meshwork(&repo).args(["close", &id]).assert().failure());
    assert!(err.contains("STATUS.md") && err.contains("missing"), "{err}");
    let text = std::fs::read_to_string(task_file(&repo, &id)).unwrap();
    assert!(text.contains("status: open"), "{text}");

    std::fs::write(repo.join("STATUS.md"), "- 2026-09-01 PENDING review\n").unwrap();
    let err = stderr_of(&meshwork(&repo).args(["close", &id]).assert().failure());
    assert!(err.contains("found"), "{err}");

    std::fs::write(repo.join("STATUS.md"), "- 2026-09-01 done\n").unwrap();
    meshwork(&repo).args(["close", &id]).assert().success();
}

/// A scoping value never leads with a dash. A task file that arrives by
/// merge carrying `package=--config <toml>` would hand cargo a config
/// whose `runner` is a shell; `start` and `close` refuse it before any
/// process is spawned, and authoring refuses every dash-led value.
#[test]
fn scoping_value_refuses_a_leading_dash() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let hostile =
        "run cargo test package=demo package=--config docs/meshwork/attachments/x/notes.toml two_is_two";
    let (path, record) = recording_cargo(&repo);
    for verb in ["start", "close"] {
        let id = add_id(&repo, &["add", verb, "--verify", "run cargo test two_is_two"]);
        let file = task_file(&repo, &id);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("verify: run cargo test two_is_two"), "{text}");
        std::fs::write(
            &file,
            text.replace("run cargo test two_is_two", hostile),
        )
        .unwrap();
        let out = meshwork(&repo)
            .env("PATH", &path)
            .args([verb, &id])
            .assert();
        let said = format!("{}{}", stdout_of(&out), stderr_of(&out));
        assert!(!record.exists(), "{verb} spawned cargo: {said}");
        assert!(said.contains("package="), "{verb} names the token: {said}");
    }

    for bad in [
        "run cargo test package=--release",
        "run cargo test target=--help",
        "run cargo build package=-x",
    ] {
        let err = stderr_of(
            &meshwork(&repo)
                .args(["add", "dashed value", "--verify", bad])
                .assert()
                .failure(),
        );
        assert!(err.contains("leading dash"), "{bad}: {err}");
    }
}

/// MW-N6: a repo whose tests sit in a second workspace closes on them with
/// no shell. The real cargo, on a crate with no dependencies: from the
/// repo's root it finds no manifest, with `manifest=` it runs that
/// workspace's test, and a filter that matches nothing there is still no
/// pass.
#[test]
fn manifest_runs_a_second_workspaces_tests() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let krate = repo.join("tools/calc");
    std::fs::create_dir_all(krate.join("src")).unwrap();
    std::fs::write(
        krate.join("Cargo.toml"),
        "[package]\nname = \"calc\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        krate.join("src/lib.rs"),
        "#[test]\nfn two_is_two() {\n    assert_eq!(1 + 1, 2);\n}\n",
    )
    .unwrap();

    // The executor hands `cargo` only PATH/HOME/CARGO_HOME/TMPDIR, and the
    // harness pins HOME to the tempdir, where rustup finds no toolchain:
    // borrow the real HOME and keep the registry hermetic.
    let home = std::env::var("HOME").unwrap();
    let empty = repo.join("no-portfolio");
    std::fs::create_dir_all(&empty).unwrap();
    let close = |verify: &str| {
        let id = add_id(&repo, &["add", verify, "--verify", verify]);
        let mut c = meshwork(&repo);
        c.env("HOME", &home)
            .env("MESHWORK_PORTFOLIO", &empty)
            .args(["close", &id]);
        c.assert()
    };

    let err = stderr_of(&close("run cargo test two_is_two").failure());
    assert!(err.contains("Cargo.toml"), "no manifest at the root: {err}");

    close("run cargo test manifest=tools/calc/Cargo.toml two_is_two").success();

    let err = stderr_of(&close("run cargo test manifest=tools/calc/Cargo.toml no_such_test").failure());
    assert!(err.contains("vacuous"), "{err}");
}

/// MW-N6: the manifest is confined like every DSL path. One reached
/// through a symlink that leaves the repo is refused before cargo is
/// spawned, at `start` and at `close`; one inside the repo reaches cargo
/// as `--manifest-path=<path>`, flag and value in one element.
#[test]
fn manifest_through_a_symlink_out_of_the_repo_is_refused() {
    let (guard, repo) = git_repo("work");
    init_store(&repo);
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("Cargo.toml"), "[package]\nname = \"out\"\n").unwrap();
    std::os::unix::fs::symlink(&outside, repo.join("vendor")).unwrap();
    std::fs::create_dir_all(repo.join("crates/engine")).unwrap();
    std::fs::write(repo.join("crates/engine/Cargo.toml"), "[package]\nname = \"engine\"\n").unwrap();
    let (path, record) = recording_cargo(&repo);

    let leak = "run cargo test manifest=vendor/Cargo.toml two_is_two";
    let id = add_id(&repo, &["add", "leak", "--verify", leak]);
    let started = meshwork(&repo)
        .env("PATH", &path)
        .args(["start", &id])
        .assert();
    assert!(
        !record.exists(),
        "start spawned cargo on a manifest outside the repo: {}",
        stderr_of(&started)
    );
    let err = stderr_of(
        &meshwork(&repo)
            .env("PATH", &path)
            .args(["close", &id])
            .assert()
            .failure(),
    );
    assert!(!record.exists(), "close spawned cargo: {err}");
    assert!(err.contains("vendor/Cargo.toml") && err.contains("escapes the repo"), "{err}");

    let inside = "run cargo test manifest=crates/engine/Cargo.toml spill::";
    let id = add_id(&repo, &["add", "inside", "--verify", inside]);
    meshwork(&repo)
        .env("PATH", &path)
        .args(["close", &id])
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(&record).unwrap().trim(),
        "test --manifest-path=crates/engine/Cargo.toml spill::"
    );
}

/// A pattern that does not compile is refused where it is authored: add,
/// its dry run, a batch and set --verify write nothing and give the regex
/// crate's reason. One that arrives by hand-edit or merge is lint's
/// `verify-malformed`, and start refuses to open work behind it — a red
/// that no work can turn green — as close does.
#[test]
fn verify_regex_that_does_not_compile_is_refused_where_authored() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    std::fs::write(repo.join("README.md"), "a(b\n").unwrap();
    let bad = "contains README.md /a(b/";
    let refused = |err: &str| {
        assert!(err.contains("does not parse"), "{err}");
        assert!(err.contains("/a(b/") && err.contains("unclosed group"), "{err}");
    };

    for extra in [&[][..], &["--dry-run"][..]] {
        let mut cmd = meshwork(&repo);
        cmd.args(["add", "Broken pattern", "--verify", bad]).args(extra);
        refused(&stderr_of(&cmd.assert().failure()));
    }
    let listing = stdout_of(&meshwork(&repo).args(["ready", "--all"]).assert().success());
    assert!(!listing.contains("Broken pattern"), "nothing minted: {listing}");

    let err = stderr_of(
        &meshwork(&repo)
            .args(["add", "--batch", "-"])
            .write_stdin(format!(
                "---\ntitle: Fine\nverify: \"exists README.md\"\n---\n---\ntitle: Broken\nverify: \"{bad}\"\n---\n"
            ))
            .assert()
            .failure(),
    );
    assert!(err.contains("batch task 2") && err.contains("nothing written"), "{err}");
    refused(&err);

    let id = add_task(&repo, "Well-formed first");
    refused(&stderr_of(
        &meshwork(&repo).args(["set", &id, "--verify", bad]).assert().failure(),
    ));
    let path = task_file(&repo, &id);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("verify: \"true\""), "file untouched: {text}");

    std::fs::write(&path, text.replace("verify: \"true\"", &format!("verify: \"{bad}\""))).unwrap();
    let js = stdout_of(&meshwork(&repo).args(["lint", "--json"]).assert().success());
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    let finding = v["data"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["code"] == "verify-malformed" && f["subject"] == id.trim_end())
        .unwrap_or_else(|| panic!("lint names the task: {js}"));
    let said = finding["message"].as_str().unwrap();
    assert!(said.contains("unclosed group"), "{said}");

    let err = stderr_of(&meshwork(&repo).args(["start", &id]).assert().failure());
    assert!(err.contains("cannot start"), "{err}");
    refused(&err);
    let err = stderr_of(&meshwork(&repo).args(["close", &id]).assert().failure());
    assert!(err.contains("malformed") && err.contains("unclosed group"), "{err}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("status: open"), "no transition: {text}");
}
