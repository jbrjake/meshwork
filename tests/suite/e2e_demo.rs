// e2e part-file: scripts/demo.sh, played end to end against the suite's
// binary. include!d from e2e.rs so test paths stay flat
// (`e2e::demo_script_closes_on_what_the_work_wrote`). The demo builds and
// tests the dependency-free crate in scripts/demo-engine with the real
// cargo: nothing to fetch, so zero network (MW-J6).

fn demo_script_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/demo.sh")
}

/// Every `--verify "<text>"` the demo files, in script order.
fn demo_verifies() -> Vec<String> {
    std::fs::read_to_string(demo_script_path())
        .unwrap()
        .split("--verify \"")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap().to_string())
        .collect()
}

/// The paths a verify's `exists` arms name.
fn exists_paths(verify: &str) -> Vec<String> {
    verify
        .split("exists ")
        .skip(1)
        .map(|rest| rest.split([',', ')']).next().unwrap().trim().to_string())
        .collect()
}

/// Run the demo the way a clone's owner does and return whether it exited
/// 0 with its transcript, stderr folded in where it was printed.
fn play_demo() -> (bool, String) {
    let portfolio = tempfile::tempdir().unwrap();
    std::fs::write(portfolio.path().join("repos.toml"), "").unwrap();
    let mut cmd = std::process::Command::new("bash");
    cmd.args(["-c", "exec \"$0\" 2>&1"]).arg(demo_script_path());
    // No session author, no trust grant, no clock pin and no registry
    // from the machine: the demo's own defaults are what is under test.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MESHWORK_") {
            cmd.env_remove(key);
        }
    }
    // The scratch crate builds plain. A coverage run's compiler flags and
    // wrappers instrument this crate, not the one under the demo.
    for key in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTDOCFLAGS",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
    ] {
        cmd.env_remove(key);
    }
    cmd.env("MESHWORK_BIN", assert_cmd::cargo::cargo_bin("meshwork"));
    cmd.env("MESHWORK_PORTFOLIO", portfolio.path());
    let out = cmd.output().expect("bash runs scripts/demo.sh");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// The demo plays green, and in the order that makes its closes mean
/// something: a close before the work is refused, the repro's run writes
/// the log the repro closes on, and the fix closes on its test.
#[test]
fn demo_script_closes_on_what_the_work_wrote() {
    let (ok, out) = play_demo();
    assert!(ok, "scripts/demo.sh exited nonzero:\n{out}");

    let at = |needle: &str| {
        out.find(needle)
            .unwrap_or_else(|| panic!("the demo never printed `{needle}`:\n{out}"))
    };
    let refused = at("stays open: verify failed — exists repro.log: no such path");
    let repro_run = at("$ cargo test spill::cliff > repro.log 2>&1");
    let log_line = at("hit the cliff at 600000000 rows");
    let closes: Vec<usize> = out
        .match_indices("doing→done (verify exit 0)")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(closes.len(), 2, "the repro and the fix both close:\n{out}");
    let fix = at("config/engine.toml");
    assert!(
        refused < repro_run && repro_run < log_line && log_line < closes[0],
        "the repro closes only after its run wrote the log:\n{out}"
    );
    assert!(
        closes[0] < fix && fix < closes[1],
        "the fix closes only after its change:\n{out}"
    );
    at("engine/spill | done | 2");
    assert!(
        !out.contains("closes against an uncommitted tree"),
        "the fix is committed before its close:\n{out}"
    );
}

/// Each verify the demo files reads what the work produces: it runs a
/// test, or it carries a `contains` arm that an empty file at every path
/// it names cannot satisfy.
#[test]
fn demo_script_verifies_refuse_an_empty_file() {
    let script = std::fs::read_to_string(demo_script_path()).unwrap();
    assert!(
        !script.contains("touch "),
        "scripts/demo.sh stands a touched file in for work"
    );
    let verifies = demo_verifies();
    assert!(
        verifies.len() >= 2,
        "scripts/demo.sh files a repro and a fix, found: {verifies:?}"
    );
    for verify in &verifies {
        if verify.starts_with("run cargo test ") {
            continue;
        }
        assert!(
            verify.contains("contains "),
            "`{verify}` closes on a file being there, whatever is in it"
        );
        let (_dir, repo) = git_repo("demo");
        init_store(&repo);
        let add = meshwork(&repo)
            .args(["add", "the work", "--verify", verify])
            .assert()
            .success();
        let id = stdout_of(&add).lines().next().unwrap().to_string();
        for path in exists_paths(verify) {
            let file = repo.join(&path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "").unwrap();
        }
        let close = meshwork(&repo).args(["close", &id]).assert().failure();
        let why = String::from_utf8_lossy(&close.get_output().stderr).into_owned();
        assert!(
            why.contains("stays open: verify failed — contains ") && why.contains(": no match"),
            "an empty file at every path `{verify}` names must not close it, got: {why}"
        );
    }
}
