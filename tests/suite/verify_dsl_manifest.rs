// `verify_dsl::` part-file (include!d from verify_dsl.rs): the `manifest=`
// token of a `run cargo` (MW-N6). Kept apart so verify_dsl.rs stays under
// the line cap.

/// MW-N6: `manifest=<path>` names the `Cargo.toml` a `run cargo` is for,
/// so a second workspace's tests need no shell. The parser keeps the token
/// as written and the executor alone spells it `--manifest-path=<path>`,
/// flag and value in one argv element, as it does `package=` and
/// `target=`. Every cargo subcommand of the grammar takes it.
#[test]
fn manifest_names_a_second_workspace() {
    use meshwork::verify_exec::spawn_argv;
    let line =
        "run cargo test manifest=crates/engine/Cargo.toml package=engine target=suite spill::";
    assert_eq!(dsl(line)[0].to_string(), line, "renders as written");
    assert_eq!(
        spawn_argv(&dsl_argv(line)),
        [
            "cargo",
            "test",
            "--manifest-path=crates/engine/Cargo.toml",
            "--package=engine",
            "--test=suite",
            "spill::"
        ]
    );
    assert_eq!(
        spawn_argv(&dsl_argv("run cargo build manifest=tools/Cargo.toml")),
        ["cargo", "build", "--manifest-path=tools/Cargo.toml"]
    );
    assert_eq!(
        spawn_argv(&dsl_argv("run cargo fmt manifest=Cargo.toml")),
        ["cargo", "fmt", "--manifest-path=Cargo.toml"]
    );
    // Beside `on=`, which stays out of the argv.
    assert_eq!(
        spawn_argv(&dsl_argv(
            "run on=ubuntu-x86_64 cargo test manifest=a_b/c.d/Cargo.toml spill::"
        )),
        [
            "cargo",
            "test",
            "--manifest-path=a_b/c.d/Cargo.toml",
            "spill::"
        ]
    );
}

/// MW-N6: the value is a repo-relative path to a file named `Cargo.toml`,
/// held to the class every DSL path is. A value that leads with a dash,
/// leaves the repo or names another file refuses where it is written, a
/// second `manifest=` refuses, and the dashed flag refuses naming the
/// token.
#[test]
fn manifest_refuses_what_is_not_a_cargo_toml_of_the_repo() {
    for (bad, says) in [
        ("run cargo test manifest=", "names a Cargo.toml"),
        ("run cargo test manifest=crates/engine", "names a Cargo.toml"),
        ("run cargo test manifest=crates/engine/", "names a Cargo.toml"),
        ("run cargo test manifest=crates/engine/cargo.toml", "names a Cargo.toml"),
        ("run cargo test manifest=crates/engine/Cargo.toml.bak", "names a Cargo.toml"),
        ("run cargo test manifest=crates/engine/xCargo.toml", "names a Cargo.toml"),
        ("run cargo test manifest=/etc/Cargo.toml", "repo-relative"),
        ("run cargo test manifest=../sibling/Cargo.toml", "traverse"),
        ("run cargo test manifest=crates/../../Cargo.toml", "traverse"),
        ("run cargo test manifest=-x/Cargo.toml", "leading dash"),
        ("run cargo test manifest=--config/Cargo.toml", "leading dash"),
        ("run cargo test manifest=a=b/Cargo.toml", "bad path token"),
        ("run cargo test manifest=a:b/Cargo.toml", "bad path token"),
        (
            "run cargo test manifest=a/Cargo.toml manifest=b/Cargo.toml",
            "one manifest=",
        ),
        (
            "run cargo test --manifest-path crates/engine/Cargo.toml",
            "manifest=<path>",
        ),
        (
            "run cargo test --manifest-path=crates/engine/Cargo.toml",
            "manifest=<path>",
        ),
    ] {
        match classify(bad) {
            Classified::Malformed(why) => assert!(why.contains(says), "{bad}: {why}"),
            other => panic!("{bad} must refuse: {}", render_class(&other)),
        }
    }
}
