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

/// The store carries tasks, and a branch that touches the store alone is
/// trusted because nothing there is built: no `manifest=` names a crate
/// inside `docs/meshwork/`. The path is read as a filesystem may read it,
/// empty and `.` steps dropped and ASCII case folded. A path that only
/// resembles the store's is a crate like any other.
#[test]
fn manifest_refuses_a_crate_inside_the_store() {
    for inside in [
        "docs/meshwork/Cargo.toml",
        "docs/meshwork/attachments/helper/Cargo.toml",
        "./docs/meshwork/attachments/Cargo.toml",
        "docs//meshwork/./attachments/Cargo.toml",
        "Docs/Meshwork/attachments/Cargo.toml",
        "docs/MESHWORK/Cargo.toml",
    ] {
        for tool in ["test", "build", "fmt"] {
            let text = format!("run cargo {tool} manifest={inside}");
            match classify(&text) {
                Classified::Malformed(why) => {
                    assert!(why.contains("inside docs/meshwork/"), "{text}: {why}");
                }
                other => panic!("{text} must refuse: {}", render_class(&other)),
            }
        }
    }
    for outside in [
        "docs/Cargo.toml",
        "docs/meshwork-tools/Cargo.toml",
        "docs/meshworks/Cargo.toml",
        "crates/docs/meshwork/Cargo.toml",
        "meshwork/Cargo.toml",
    ] {
        let text = format!("run cargo test manifest={outside}");
        assert!(
            matches!(classify(&text), Classified::Dsl(_)),
            "{text} names no crate of the store"
        );
    }
}
