//! `runner::` — what a clone's runners are and which one a `run` goes to
//! (DESIGN §12b Runners, MW-E6/E7). Nothing in this tier spawns: the
//! route that does is `e2e::runner_*`.

use meshwork::runner::{
    candidates, choose, here, load, os_release, parse_file, product_version, Description, Runner,
    FILE,
};
use meshwork::verify_on::On;

fn on(text: &str) -> On {
    On::parse(text).unwrap_or_else(|e| panic!("on={text}: {e}"))
}

fn described(text: &str) -> Description {
    Description::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

const TWO: &str = r#"
[[runner]]
name = "sierra"
platform = "ubuntu"
arch = "x86_64"
version = "24.04"
command = ["../homelab/scripts/lab", "box", "verify", "sierra"]
timeout = 900

[[runner]]
name = "victor"
platform = "ubuntu"
arch = "x86_64"
version = "22.04"
command = ["ssh", "victor", "runner"]
"#;

/// The clone of these tests: two boxes from a file, then a machine whose
/// description does not depend on where the suite runs.
fn clone_runners() -> Vec<Runner> {
    let mut runners = parse_file(TWO).unwrap();
    runners.push(Runner {
        description: described("macos-aarch64-27.2"),
        ..here()
    });
    runners
}

/// MW-E6: a description satisfies an `on=` when the platform matches (or
/// the `on=` says `linux` and the platform is a distribution), the arch
/// matches or is `any`, and the version is in the range. A machine the
/// `on=` does not describe never satisfies it, so a Linux pass cannot
/// close work that asks for macOS.
#[test]
fn a_description_satisfies_its_on() {
    for (description, need, satisfied) in [
        // The platform, and `linux` for every distribution.
        ("macos-aarch64-27.2", "macos", true),
        ("ubuntu-x86_64-24.04", "macos", false),
        ("macos-aarch64-27.2", "linux", false),
        ("ubuntu-x86_64-24.04", "linux", true),
        ("opensuse-leap-x86_64-15.6", "linux", true),
        ("opensuse-leap-x86_64-15.6", "opensuse-leap", true),
        ("ubuntu-x86_64-24.04", "debian", false),
        // The arch, and `any`.
        ("ubuntu-x86_64-24.04", "ubuntu-x86_64", true),
        ("ubuntu-x86_64-24.04", "ubuntu-aarch64", false),
        ("ubuntu-x86_64-24.04", "ubuntu-any", true),
        ("ubuntu-aarch64-24.04", "linux-aarch64", true),
        // `N`: that version and its point releases.
        ("ubuntu-x86_64-24.04", "ubuntu-x86_64-24", true),
        ("ubuntu-x86_64-24.04.1", "ubuntu-x86_64-24.04", true),
        ("ubuntu-x86_64-24.10", "ubuntu-x86_64-24.04", false),
        ("ubuntu-x86_64-22.04", "ubuntu-x86_64-24", false),
        ("ubuntu-x86_64-240.04", "ubuntu-x86_64-24", false),
        ("macos-aarch64-27", "macos-any-27.0", true),
        // `N+`: at least.
        ("ubuntu-x86_64-24.04", "ubuntu-x86_64-24.04+", true),
        ("ubuntu-x86_64-26.04", "ubuntu-x86_64-24.04+", true),
        ("ubuntu-x86_64-24.04.1", "ubuntu-x86_64-24.04+", true),
        ("ubuntu-x86_64-22.04", "ubuntu-x86_64-24.04+", false),
        ("ubuntu-x86_64-24.4", "ubuntu-x86_64-24.10+", false),
        // `N..M`: both ends in, and the last end with its point releases.
        ("debian-x86_64-12", "debian-any-12..13", true),
        ("debian-x86_64-13.2", "debian-any-12..13", true),
        ("debian-x86_64-11.9", "debian-any-12..13", false),
        ("debian-x86_64-14", "debian-any-12..13", false),
        ("macos-aarch64-26.4", "macos-aarch64-26.2..26.4", true),
        ("macos-aarch64-26.4.1", "macos-aarch64-26.2..26.4", true),
        ("macos-aarch64-26.5", "macos-aarch64-26.2..26.4", false),
    ] {
        assert_eq!(
            described(description).satisfies(Some(&on(need))),
            satisfied,
            "{description} against on={need}"
        );
    }
    assert!(
        described("ubuntu-x86_64-24.04").satisfies(None),
        "a run with no on= is satisfied by every description"
    );
}

/// A description is `on=`'s spelling with every part present, and it
/// renders as it was written.
#[test]
fn a_description_has_every_part() {
    for good in [
        "macos-aarch64-27.2",
        "ubuntu-x86_64-24.04",
        "opensuse-leap-x86_64-15.6",
    ] {
        assert_eq!(described(good).to_string(), good);
    }
    for bad in [
        "",
        "ubuntu",
        "ubuntu-x86_64",
        "ubuntu-24.04",
        "ubuntu-any-24.04",
        "ubuntu-x86_64-24.04+",
        "ubuntu-x86_64-22..24",
        "ubuntu-x86_64-24.04-lts",
        "x86_64-24.04",
        "Ubuntu-x86_64-24.04",
        "ubuntu-x86_64-24.04\nmacos-aarch64-27",
    ] {
        assert!(
            Description::parse(bad).is_err(),
            "{bad:?} must not be a description"
        );
    }
}

/// MW-E7: a `run` goes to the first runner, in the file's order, whose
/// description satisfies it; the machine comes last. A `run` that asks
/// for no platform is satisfied by every runner, so it goes to the first
/// the clone lists.
#[test]
fn first_runner_in_file_order_takes_the_run() {
    let runners = clone_runners();
    let names: Vec<&str> = runners.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        ["sierra", "victor", "here"],
        "the file's order, then the machine"
    );
    assert_eq!(
        runners[0].command,
        ["../homelab/scripts/lab", "box", "verify", "sierra"]
    );
    assert_eq!(runners[0].timeout, Some(std::time::Duration::from_mins(15)));
    assert_eq!(runners[1].timeout, None);

    let goes_to = |need: Option<&str>| {
        let need = need.map(on);
        choose(&runners, need.as_ref(), None).map(|r| r.name.clone())
    };
    assert_eq!(goes_to(None).unwrap(), "sierra");
    assert_eq!(goes_to(Some("linux")).unwrap(), "sierra");
    assert_eq!(goes_to(Some("ubuntu-x86_64-24.04+")).unwrap(), "sierra");
    assert_eq!(goes_to(Some("ubuntu-any-22")).unwrap(), "victor");

    // The machine is a runner like the others, and the last one tried.
    assert_eq!(goes_to(Some("macos")).unwrap(), "here");
    assert_eq!(goes_to(Some("macos-aarch64-27+")).unwrap(), "here");
    let alone = [here()];
    assert_eq!(choose(&alone, None, None).unwrap().name, "here");
}

/// MW-E7: when no runner satisfies, the refusal names the need and every
/// runner the clone has, each with its description.
#[test]
fn none_satisfies_names_the_need_and_every_runner() {
    let runners = clone_runners();
    let need = on("ubuntu-aarch64-26+");
    let err = choose(&runners, Some(&need), None).unwrap_err();
    for part in [
        "on=ubuntu-aarch64-26+",
        "sierra (ubuntu-x86_64-24.04)",
        "victor (ubuntu-x86_64-22.04)",
        "here (macos-aarch64-27.2)",
    ] {
        assert!(err.contains(part), "{part} is missing from: {err}");
    }
}

/// MW-E7: a `run` is offered to every runner that satisfies it, in the
/// file's order with the machine last, so one that is down can be passed
/// over for the next. Narrowed to one runner, there is no next.
#[test]
fn every_runner_that_satisfies_is_tried_in_order() {
    let runners = clone_runners();
    let names = |need: Option<&str>, only: Option<&str>| {
        let need = need.map(on);
        candidates(&runners, need.as_ref(), only)
            .map(|found| found.iter().map(|r| r.name.clone()).collect::<Vec<_>>())
    };
    assert_eq!(names(None, None).unwrap(), ["sierra", "victor", "here"]);
    assert_eq!(names(Some("linux"), None).unwrap(), ["sierra", "victor"]);
    assert_eq!(names(Some("ubuntu-any-22"), None).unwrap(), ["victor"]);
    assert_eq!(names(Some("macos"), None).unwrap(), ["here"]);
    assert_eq!(names(None, Some("victor")).unwrap(), ["victor"]);
    assert!(names(Some("windows"), None)
        .unwrap_err()
        .contains("on=windows"));
    assert!(names(Some("macos"), Some("sierra")).is_err());
}

/// `MESHWORK_RUNNER` narrows the choice to one runner, which must still
/// satisfy the `run`: it picks among the runners that could take it and
/// never sends a `run` where its `on=` does not point.
#[test]
fn a_named_runner_must_still_satisfy() {
    let runners = clone_runners();
    let need = on("ubuntu-x86_64");
    assert_eq!(
        choose(&runners, Some(&need), Some("victor")).unwrap().name,
        "victor"
    );
    assert_eq!(choose(&runners, None, Some("here")).unwrap().name, "here");

    let err = choose(&runners, Some(&on("ubuntu-any-24")), Some("victor")).unwrap_err();
    assert!(
        err.contains("victor")
            && err.contains("ubuntu-x86_64-22.04")
            && err.contains("on=ubuntu-any-24"),
        "{err}"
    );
    let err = choose(&runners, None, Some("tango")).unwrap_err();
    assert!(
        err.contains("tango") && err.contains("sierra") && err.contains("here"),
        "{err}"
    );
}

/// MW-E7: a file that cannot be read whole refuses, and says which runner
/// and why. Nothing is skipped: a runner left out would be a build on the
/// machine that nobody asked for.
#[test]
fn a_file_that_is_not_whole_is_refused() {
    let entry = |lines: &str| format!("[[runner]]\n{lines}\n");
    let whole = "name = \"sierra\"\nplatform = \"ubuntu\"\narch = \"x86_64\"\nversion = \"24.04\"\ncommand = [\"lab\"]";
    assert_eq!(parse_file(&entry(whole)).unwrap().len(), 1);
    assert!(
        parse_file("").unwrap().is_empty(),
        "an empty file names no runner"
    );

    let without = |key: &str| {
        entry(
            &whole
                .lines()
                .filter(|l| !l.starts_with(key))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    };
    let with = |line: &str| {
        let key = line.split(' ').next().unwrap();
        format!("{}{line}\n", without(key))
    };
    for (text, says) in [
        ("[[runner]\nname = 1".to_string(), ""),
        (without("name"), "name"),
        (without("platform"), "platform"),
        (without("arch"), "arch"),
        (without("version"), "version"),
        (without("command"), "command"),
        (format!("{}host = \"sierra\"\n", entry(whole)), "host"),
        (format!("default = \"sierra\"\n{}", entry(whole)), "default"),
        (format!("{}{}", entry(whole), entry(whole)), "used twice"),
        (with("name = \"here\""), "the machine's own"),
        (with("name = \"sierra one\""), "letters, digits"),
        (with("name = \"\""), "letters, digits"),
        (with("platform = \"Ubuntu\""), "platform"),
        (with("platform = \"x86_64\""), "platform"),
        (with("arch = \"any\""), "arch"),
        (with("arch = \"arm64\""), "arch"),
        (with("version = \"24.04+\""), "version"),
        (with("version = \"noble\""), "version"),
        (with("command = []"), "command"),
        (with("command = [\"\"]"), "command"),
        (with("command = \"lab box verify\""), "command"),
        (format!("{}timeout = 0\n", entry(whole)), "timeout"),
        (format!("{}timeout = \"900\"\n", entry(whole)), "timeout"),
    ] {
        match parse_file(&text) {
            Err(why) => assert!(why.contains(says), "{text:?}: {why}"),
            Ok(runners) => panic!("{text:?} was read as {} runner(s)", runners.len()),
        }
    }
}

/// The clone's file sits beside the approvals. With no file the clone has
/// one runner, the machine; a file that does not read refuses and names
/// its path. The file is the clone's own only where git can say it tracks
/// none of it: outside a repository it is refused whole.
#[test]
fn load_reads_the_clones_file_and_ends_with_the_machine() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let names = |root: &std::path::Path| -> Vec<String> {
        load(root).unwrap().into_iter().map(|r| r.name).collect()
    };
    assert_eq!(names(root), ["here"]);

    let cache = root.join("docs/meshwork/.cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("runners.toml"), TWO).unwrap();
    let unvouched = load(root).unwrap_err();
    assert!(
        unvouched.contains(FILE) && unvouched.contains("git could not say"),
        "{unvouched}"
    );
    crate::common::git(root, &["init", "-q"]);
    assert_eq!(names(root), ["sierra", "victor", "here"]);

    std::fs::write(
        cache.join("runners.toml"),
        format!("{TWO}\n[[runner]]\nname = \"here\"\n"),
    )
    .unwrap();
    let err = load(root).unwrap_err();
    assert!(err.contains("docs/meshwork/.cache/runners.toml"), "{err}");
}

/// `linux` is every distribution and no other system: a Windows box and a
/// Mac satisfy an `on=linux` no more than each other's.
#[test]
fn fails_closed_on_linux_for_what_is_no_linux() {
    for (description, satisfied) in [
        ("windows-x86_64-11", false),
        ("macos-aarch64-27.2", false),
        ("ubuntu-x86_64-24.04", true),
    ] {
        assert_eq!(
            described(description).satisfies(Some(&on("linux"))),
            satisfied,
            "{description} for on=linux"
        );
    }
}

/// A machine whose version cannot be read satisfies no `on=` that asks
/// for one: a range it cannot be held to is a range it does not meet.
#[test]
fn fails_closed_on_a_range_for_a_machine_with_no_version() {
    let unversioned = Description {
        version: None,
        ..described("arch-x86_64-1")
    };
    assert!(unversioned.satisfies(Some(&on("arch"))));
    assert!(unversioned.satisfies(Some(&on("arch-x86_64"))));
    for ranged in ["arch-x86_64-1", "arch-any-1+", "arch-x86_64-1..9"] {
        assert!(
            !unversioned.satisfies(Some(&on(ranged))),
            "no version satisfied on={ranged}"
        );
    }
}

/// A file that is there and cannot be read is refused, never read as a
/// clone with no runners: that would send the build to the machine.
#[test]
fn fails_closed_on_a_file_that_cannot_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    crate::common::git(root, &["init", "-q"]);
    std::fs::create_dir_all(root.join(FILE)).unwrap();
    let err = load(root).unwrap_err();
    assert!(err.contains(FILE) && err.contains("does not read"), "{err}");
}

/// The machine is described with no process spawned: platform and arch
/// from the build target, the version from the system's own file.
#[test]
fn here_is_described_from_the_machine() {
    let me = here();
    assert!(me.is_here() && me.command.is_empty());
    assert_eq!(me.description.arch, std::env::consts::ARCH);
    match std::env::consts::OS {
        "macos" => {
            assert_eq!(me.description.platform, "macos");
            assert!(
                me.description.version.is_some(),
                "SystemVersion.plist was not read"
            );
        }
        "linux" => assert!(!matches!(
            me.description.platform.as_str(),
            "macos" | "windows"
        )),
        other => assert_eq!(me.description.platform, other),
    }
    // What it reads, on text: an os-release file, and macOS's plist.
    let ubuntu = "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nID=ubuntu\nID_LIKE=debian\n";
    assert_eq!(
        os_release(ubuntu),
        (Some("ubuntu".into()), Some("24.04".into()))
    );
    let rolling = "NAME=\"Arch Linux\"\nID=arch\nBUILD_ID=rolling\n";
    assert_eq!(os_release(rolling), (Some("arch".into()), None));
    let leap = "ID=\"opensuse-leap\"\nVERSION_ID='15.6'\n";
    assert_eq!(
        os_release(leap),
        (Some("opensuse-leap".into()), Some("15.6".into()))
    );
    assert_eq!(os_release("ID=\"Not An Id\"\n"), (None, None));
    let plist = "<dict>\n\t<key>ProductName</key>\n\t<string>macOS</string>\n\t<key>ProductVersion</key>\n\t<string>27.2</string>\n</dict>";
    assert_eq!(product_version(plist), Some("27.2".into()));
    assert_eq!(product_version("<dict></dict>"), None);
}
