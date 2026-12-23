// `verify_dsl::` part-file (include!d from verify_dsl.rs): the `on=` token
// of a `run` (MW-E6). Kept apart so verify_dsl.rs stays under the line cap.

use meshwork::verify_on::{Arch, On, Range, Version};

fn run_on(text: &str) -> Option<On> {
    match dsl(text).remove(0) {
        meshwork::verify_dsl::Predicate::Run { on, .. } => on,
        other => panic!("{text} is not a run predicate: {other}"),
    }
}

fn version(parts: &[u32]) -> Version {
    Version(parts.to_vec())
}

/// MW-E6: a `run` may name the platform its pass must come from, between
/// `run` and the tool — a platform, then an architecture, then a version
/// range. The predicate renders as written, and the token is read by the
/// parser and is no part of the argv the executor spells.
#[test]
fn run_on_names_a_platform() {
    let cases: [(&str, &str, Option<Arch>, Option<Range>); 9] = [
        ("macos", "macos", None, None),
        ("windows", "windows", None, None),
        ("linux-aarch64", "linux", Some(Arch::Aarch64), None),
        ("ubuntu-any", "ubuntu", None, None),
        (
            "macos-aarch64-27",
            "macos",
            Some(Arch::Aarch64),
            Some(Range::Line(version(&[27]))),
        ),
        (
            "ubuntu-x86_64-24.04+",
            "ubuntu",
            Some(Arch::X86_64),
            Some(Range::AtLeast(version(&[24, 4]))),
        ),
        (
            "debian-any-12..13.2",
            "debian",
            None,
            Some(Range::Between(version(&[12]), version(&[13, 2]))),
        ),
        // A distribution's id may carry a dash: the arch word ends it.
        ("opensuse-leap", "opensuse-leap", None, None),
        (
            "opensuse-leap-x86_64-15.6",
            "opensuse-leap",
            Some(Arch::X86_64),
            Some(Range::Line(version(&[15, 6]))),
        ),
    ];
    for (token, platform, arch, range) in cases {
        let line = format!("run on={token} cargo test package=demo target=suite spill::");
        let on = run_on(&line).unwrap_or_else(|| panic!("{line}: no on= was read"));
        assert_eq!(on.platform, platform, "{line}");
        assert_eq!(on.arch, arch, "{line}");
        assert_eq!(on.range, range, "{line}");
        assert_eq!(dsl(&line)[0].to_string(), line, "renders as written");
        assert_eq!(
            meshwork::verify_exec::spawn_argv(&dsl_argv(&line)),
            [
                "cargo",
                "test",
                "--package=demo",
                "--test=suite",
                "spill::"
            ],
            "{line}: the token never reaches the argv"
        );
    }
    assert!(
        run_on("run cargo test spill::").is_none(),
        "a run with no on= asks for no platform"
    );
    // `all(…)` over two runs asks for a pass from each.
    let both = dsl("all(run on=macos cargo test a::, run on=linux cargo test a::)");
    let platforms: Vec<String> = both
        .iter()
        .map(|p| match p {
            meshwork::verify_dsl::Predicate::Run { on: Some(on), .. } => on.platform.clone(),
            other => panic!("not a run with on=: {other}"),
        })
        .collect();
    assert_eq!(platforms, ["macos", "linux"]);
}

/// MW-E6: `linux` names every distribution, and a version means nothing
/// across them, so `linux` with a range is refused where it is written and
/// the refusal says to name a distribution.
#[test]
fn run_on_refuses_a_range_under_linux() {
    for bad in [
        "run on=linux-x86_64-24 cargo test a::",
        "run on=linux-any-6+ cargo test a::",
        "run on=linux-aarch64-22..24 cargo test a::",
    ] {
        match classify(bad) {
            Classified::Malformed(why) => assert!(
                why.contains("linux takes no range") && why.contains("distribution"),
                "{bad}: {why}"
            ),
            other => panic!("{bad} must refuse: {}", render_class(&other)),
        }
    }
    for good in ["run on=linux cargo test a::", "run on=linux-x86_64 cargo test a::"] {
        assert!(matches!(classify(good), Classified::Dsl(_)), "{good}");
    }
}

/// Malformed `on=` text refuses where it is authored, as every
/// keyword-led verify does, and never falls to legacy shell. Each refusal
/// names what to write in its place.
#[test]
fn run_on_refuses_malformed_text() {
    for (bad, says) in [
        ("run on= cargo test a::", "needs a platform"),
        ("run on=macOS cargo test a::", "bad on= token"),
        ("run on=mac;os cargo test a::", "bad on= token"),
        ("run on=$(uname) cargo test a::", "bad on= token"),
        ("run on=ubuntu-x86_64->=24 cargo test a::", "bad on= token"),
        ("run on=ubuntu-x86_64-24<26 cargo test a::", "bad on= token"),
        // An arch with no platform before it.
        ("run on=x86_64 cargo test a::", "leads with a platform"),
        ("run on=any-24 cargo test a::", "leads with a platform"),
        ("run on=-x86_64 cargo test a::", "leads with a platform"),
        // The spellings other tools use for the two architectures.
        ("run on=ubuntu-arm64 cargo test a::", "aarch64"),
        ("run on=ubuntu-amd64-24 cargo test a::", "x86_64"),
        // A range follows an arch, and `any` is the arch that asks for none.
        ("run on=ubuntu-24.04 cargo test a::", "on=ubuntu-any-24.04"),
        ("run on=ubuntu--24 cargo test a::", "bad on= token"),
        ("run on=ubuntu-x86_64-24.04-lts cargo test a::", "one range"),
        ("run on=ubuntu-x86_64- cargo test a::", "bad on= token"),
        ("run on=24.04 cargo test a::", "leads with a platform"),
        ("run on=c++ cargo test a::", "bad on= token"),
        ("run on=macos-aarch64-27.+ cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-27.. cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-..27 cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-27.x cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-+ cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-26+27 cargo test a::", "N, N+ or N..M"),
        ("run on=macos-aarch64-27..26.4 cargo test a::", "empty"),
        // One token, and only between `run` and the tool.
        ("run on=macos on=linux cargo test a::", "one on="),
        ("run cargo test on=macos a::", "between run and the tool"),
        ("run on=macos", "run needs <tool>"),
    ] {
        match classify(bad) {
            Classified::Malformed(why) => assert!(why.contains(says), "{bad}: {why}"),
            other => panic!("{bad} must refuse: {}", render_class(&other)),
        }
    }
}

/// A `run` that names a platform is never run as though it named none:
/// where no runner of the clone satisfies it, the executor refuses it and
/// spawns nothing. This suite runs on no Windows machine.
#[test]
fn run_on_is_refused_where_no_runner_satisfies() {
    let dir = tempfile::tempdir().unwrap();
    let err = execute(dir.path(), &dsl("run on=windows cargo fmt")).unwrap_err();
    assert!(err.contains("on=windows") && err.contains("no runner"), "{err}");
    assert!(err.contains("here ("), "names what the clone has: {err}");
}

/// A tool is what a `run` starts; the refusals name it so.
#[test]
fn run_on_leaves_the_tool_its_own_name() {
    for (bad, says) in [
        ("run rustc main.rs", "unknown tool: rustc"),
        ("run on=macos rustc main.rs", "unknown tool: rustc"),
        ("run cargo publish", "cargo takes test, build, fmt"),
        ("run", "run needs <tool> <subcommand>"),
    ] {
        match classify(bad) {
            Classified::Malformed(why) => assert!(why.contains(says), "{bad}: {why}"),
            other => panic!("{bad} must refuse: {}", render_class(&other)),
        }
    }
}
