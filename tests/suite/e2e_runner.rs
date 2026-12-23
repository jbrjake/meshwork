// `e2e::runner_*` (MW-E6, MW-E7; DESIGN §12b Runners): a `run` goes to the
// runner the clone names, through the stub in `tests/bin/runner`. The stub
// box is always a platform this machine is not, so the suite reads the
// same on macOS and on Linux.

/// A box the machine is not: its description, and an `on=` only it takes.
fn another_platform() -> (&'static str, &'static str) {
    if meshwork::runner::here().description.platform == "macos" {
        ("ubuntu-x86_64-24.04", "ubuntu-x86_64-24.04+")
    } else {
        ("macos-aarch64-27.2", "macos-aarch64")
    }
}

/// A store whose clone names one runner, `sierra`, reached by the stub.
/// Returns the repo, the stub's state directory and a PATH that leads with
/// a recording `cargo`, so a build on the machine is seen if one happens.
struct RunnerClone {
    _guard: tempfile::TempDir,
    repo: std::path::PathBuf,
    state: std::path::PathBuf,
    path: String,
    cargo_record: std::path::PathBuf,
}

impl RunnerClone {
    fn new() -> Self {
        let (guard, repo) = git_repo("work");
        init_store(&repo);
        let state = guard.path().join("sierra");
        std::fs::create_dir_all(&state).unwrap();
        std::fs::write(state.join("description"), format!("{}\n", another_platform().0)).unwrap();
        let (path, cargo_record) = recording_cargo(&repo);
        let clone = Self {
            _guard: guard,
            repo,
            state,
            path,
            cargo_record,
        };
        clone.name_runner(another_platform().0, "");
        clone
    }

    /// Write the clone's file: `sierra` as `description`, plus `extra` keys.
    fn name_runner(&self, description: &str, extra: &str) {
        let (platform_arch, version) = description.rsplit_once('-').unwrap();
        let (platform, arch) = platform_arch.rsplit_once('-').unwrap();
        let stub = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bin/runner");
        let cache = self.repo.join("docs/meshwork/.cache");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(
            cache.join("runners.toml"),
            format!(
                "[[runner]]\nname = \"sierra\"\nplatform = \"{platform}\"\narch = \"{arch}\"\n\
                 version = \"{version}\"\ncommand = [\"{}\", \"{}\"]\n{extra}",
                stub.display(),
                self.state.display()
            ),
        )
        .unwrap();
    }

    fn verb(&self, verb: &str, id: &str) -> assert_cmd::assert::Assert {
        meshwork(&self.repo)
            .env("PATH", &self.path)
            .args([verb, id])
            .assert()
    }

    fn add(&self, verify: &str) -> String {
        add_id(&self.repo, &["add", verify, "--verify", verify])
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.state.join("calls")).unwrap_or_default()
    }

    fn done_line(&self, id: &str) -> String {
        let text = std::fs::read_to_string(task_file(&self.repo, id)).unwrap();
        text.lines()
            .find(|l| l.contains("→done"))
            .unwrap_or_else(|| panic!("no done line:\n{text}"))
            .to_string()
    }
}

/// MW-E7: a `run` goes to the first runner whose description satisfies it.
/// The binary asks the runner to describe itself, then hands it the argv
/// as the executor spells it, from the repo root; the `on=` token is no
/// part of it. A pass off the machine says where on the done line and
/// under the close; a pass here keeps the bytes it has.
#[test]
fn runner_routes_a_run() {
    let clone = RunnerClone::new();
    let (description, need) = another_platform();
    let place = format!("sierra ({description})");

    let id = clone.add(&format!("run on={need} cargo test package=demo spill::"));
    let out = stdout_of(&clone.verb("close", &id).success());
    assert_eq!(clone.calls(), "describe\nrun\n", "asked what it is, then run");
    assert_eq!(
        std::fs::read_to_string(clone.state.join("argv")).unwrap(),
        "cargo\ntest\n--package=demo\nspill::\n"
    );
    assert_eq!(
        std::fs::read_to_string(clone.state.join("cwd")).unwrap().trim(),
        clone.repo.canonicalize().unwrap().to_str().unwrap(),
        "the command starts at the repo root"
    );
    assert!(!clone.cargo_record.exists(), "nothing was built on the machine");
    assert!(clone.done_line(&id).ends_with(&format!(" on {place}")), "{}", clone.done_line(&id));
    assert!(out.contains(&format!("ran on {place}")), "{out}");

    // A run that asks for no platform goes to the first runner listed.
    let id = clone.add("run cargo test spill::");
    clone.verb("close", &id).success();
    assert!(clone.done_line(&id).ends_with(&format!(" on {place}")));
    assert!(!clone.cargo_record.exists());

    // Narrowed to the machine, the same run is built here, and its done
    // line says nothing of where.
    let id = clone.add("run cargo test here::");
    let out = meshwork(&clone.repo)
        .env("PATH", &clone.path)
        .env("MESHWORK_RUNNER", "here")
        .args(["close", &id])
        .assert()
        .success();
    assert_eq!(std::fs::read_to_string(&clone.cargo_record).unwrap().trim(), "test here::");
    assert!(!clone.done_line(&id).contains(" on "), "{}", clone.done_line(&id));
    assert!(!stdout_of(&out).contains("ran on"));

    // Two runs, one for each: the line names both, in order.
    let mine = meshwork::runner::here().description;
    let both = format!(
        "all(run on={} cargo test a::, run on={need} cargo test b::)",
        mine.platform
    );
    let id = clone.add(&both);
    clone.verb("close", &id).success();
    assert!(
        clone.done_line(&id).ends_with(&format!(" on here ({mine}), {place}")),
        "{}",
        clone.done_line(&id)
    );

    // `verify` and `start`'s red-check take the same route.
    let id = clone.add(&format!("run on={need} cargo test c::"));
    std::fs::remove_file(clone.state.join("calls")).unwrap();
    let out = stdout_of(&clone.verb("verify", &id).success());
    assert!(out.contains(&format!("ran on {place}")), "{out}");
    clone.verb("start", &id).success();
    assert_eq!(clone.calls(), "describe\nrun\ndescribe\nrun\n");

    // The judge is the one a run here has: a filter that matched nothing
    // on the box is no pass.
    std::fs::write(clone.state.join("output"), "test result: ok. 0 passed; 0 failed\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("vacuous"), "{err}");
}

/// MW-E7: when no runner satisfies a `run`, the verify is refused before
/// anything is spawned, here or on a runner, naming the need and every
/// runner the clone has. One such `run` refuses the whole `all(…)`. A
/// clone's file that is not whole refuses every `run` and no native
/// predicate.
#[test]
fn runner_refuses_when_none_satisfies() {
    let clone = RunnerClone::new();
    let (description, _) = another_platform();
    for verify in [
        "run on=windows cargo test a::",
        "all(run cargo test a::, run on=windows-any-11 cargo test b::)",
    ] {
        let id = clone.add(verify);
        let err = stderr_of(&clone.verb("close", &id).failure());
        assert!(err.contains("on=windows"), "names the need: {err}");
        assert!(err.contains(&format!("sierra ({description})")), "{err}");
        assert!(err.contains("here ("), "names the machine too: {err}");
        assert_eq!(clone.calls(), "", "no runner was called: {err}");
        assert!(!clone.cargo_record.exists(), "nothing was built here: {err}");
    }

    let cache = clone.repo.join("docs/meshwork/.cache/runners.toml");
    let whole = std::fs::read_to_string(&cache).unwrap();
    std::fs::write(&cache, format!("{whole}host = \"sierra\"\n")).unwrap();
    let id = clone.add("run cargo test a::");
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("docs/meshwork/.cache/runners.toml") && err.contains("host"), "{err}");
    assert_eq!(clone.calls(), "");
    assert!(!clone.cargo_record.exists(), "a file that is not whole built here: {err}");
    std::fs::write(clone.repo.join("NOTES.md"), "x\n").unwrap();
    let native = clone.add("exists NOTES.md");
    clone.verb("close", &native).success();
}

/// MW-E7: a `run` no runner of this clone satisfies is said wherever a
/// session meets it, and stops none of them. `add --verify` and `set
/// --verify` note it and write the task, since another clone may have
/// the runner; `start` says it where its red-check would have run and
/// still claims the task; `lint` reports it. Nothing is spawned for any.
#[test]
fn runner_absence_is_said_at_authoring_start_and_lint() {
    let clone = RunnerClone::new();
    let verify = "run on=windows cargo test a::";
    let said_so = |err: &str| {
        assert!(err.contains("on=windows") && err.contains("no runner"), "{err}");
        assert!(err.contains("cannot close in this clone"), "{err}");
    };

    let added = meshwork(&clone.repo)
        .args(["add", "Windows work", "--verify", verify])
        .assert()
        .success();
    said_so(&stderr_of(&added));
    let id = stdout_of(&added).lines().next().unwrap().to_string();
    let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
    assert!(text.contains(verify), "written all the same: {text}");

    let other = clone.add("exists NOTES.md");
    let set = meshwork(&clone.repo)
        .args(["set", &other, "--verify", verify])
        .assert()
        .success();
    said_so(&stderr_of(&set));

    let started = clone.verb("start", &id).success();
    said_so(&stderr_of(&started));
    let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
    assert!(text.contains("status: doing"), "start still claims it: {text}");

    let lint = meshwork(&clone.repo).arg("lint").assert();
    let out = format!("{}{}", stdout_of(&lint), stderr_of(&lint));
    assert!(out.contains("verify-no-runner") && out.contains(&id), "{out}");

    assert_eq!(clone.calls(), "", "no runner was called");
    assert!(!clone.cargo_record.exists(), "nothing was built here");

    // A run some runner of the clone takes draws no note.
    let fine = meshwork(&clone.repo)
        .args(["add", "Any work", "--verify", "run cargo test a::"])
        .assert()
        .success();
    assert!(!stderr_of(&fine).contains("no runner"), "{}", stderr_of(&fine));
}

/// MW-E7: a runner states its own description before a run, and one that
/// differs from the clone's record is refused, naming both. The run is
/// never asked for: a box upgraded under its record stops closing work
/// until the record is corrected.
#[test]
fn runner_refuses_a_description_that_differs() {
    let clone = RunnerClone::new();
    let (description, need) = another_platform();
    let upgraded = format!("{description}.9");
    std::fs::write(clone.state.join("description"), format!("{upgraded}\n")).unwrap();
    let id = clone.add(&format!("run on={need} cargo test a::"));
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains(&upgraded) && err.contains(description), "names both: {err}");
    assert!(err.contains("sierra"), "{err}");
    assert_eq!(clone.calls(), "describe\n", "the run was never asked for");

    // What is not a description at all is refused the same way.
    std::fs::write(clone.state.join("description"), "Welcome to the box\nubuntu\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("describe"), "{err}");
    assert_eq!(clone.calls(), "describe\ndescribe\n");

    // The record corrected, the run goes through.
    clone.name_runner(&upgraded, "");
    std::fs::write(clone.state.join("description"), format!("{upgraded}\n")).unwrap();
    clone.verb("close", &id).success();
    assert!(clone.done_line(&id).ends_with(&format!(" on sierra ({upgraded})")));
}

/// MW-E7: a runner that cannot be reached, fails or passes its timeout
/// fails the verify, and no other runner is tried — a box that is down
/// never becomes a build on the machine.
#[test]
fn runner_down_never_builds_here() {
    let clone = RunnerClone::new();
    let id = clone.add("run cargo test a::");
    let stays_open = |why: &str| {
        let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
        assert!(text.contains("status: open"), "{why}: {text}");
        assert!(!clone.cargo_record.exists(), "{why}: built on the machine");
    };

    std::fs::write(clone.state.join("down"), "").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("Connection refused"), "{err}");
    stays_open("the box is down");
    std::fs::remove_file(clone.state.join("down")).unwrap();

    std::fs::write(clone.state.join("exit"), "101\n").unwrap();
    std::fs::write(clone.state.join("output"), "test a::b ... FAILED\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("FAILED"), "{err}");
    stays_open("the run failed on the box");
    std::fs::remove_file(clone.state.join("exit")).unwrap();
    std::fs::remove_file(clone.state.join("output")).unwrap();

    // The runner's own timeout holds its run.
    clone.name_runner(another_platform().0, "timeout = 1\n");
    std::fs::write(clone.state.join("sleep"), "5\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("timeout after 1"), "{err}");
    stays_open("the run passed its timeout");
    std::fs::remove_file(clone.state.join("sleep")).unwrap();

    // A command that cannot be started is the same failure.
    let cache = clone.repo.join("docs/meshwork/.cache/runners.toml");
    let text = std::fs::read_to_string(&cache).unwrap();
    std::fs::write(&cache, text.replace("tests/bin/runner", "tests/bin/no-such-runner")).unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra"), "{err}");
    stays_open("the command is not there");
}
