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

/// The words a stub box was called with, a line each.
fn calls_of(state: &std::path::Path) -> String {
    std::fs::read_to_string(state.join("calls")).unwrap_or_default()
}

/// A store whose clone names one runner, `sierra`, reached by the stub.
/// Returns the repo, the stub's state directory and a PATH that leads with
/// a recording `cargo`, so a build on the machine is seen if one happens.
struct RunnerClone {
    _guard: tempfile::TempDir,
    repo: std::path::PathBuf,
    state: std::path::PathBuf,
    /// The state of a second stub box, `tango`, which `name_two` lists.
    second: std::path::PathBuf,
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
        let second = guard.path().join("tango");
        std::fs::create_dir_all(&second).unwrap();
        std::fs::write(second.join("description"), format!("{}\n", another_platform().0)).unwrap();
        let (path, cargo_record) = recording_cargo(&repo);
        let clone = Self {
            _guard: guard,
            repo,
            state,
            second,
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

    /// Write the clone's file with two boxes of one description: `sierra`,
    /// with `extra` keys, then `tango`.
    fn name_two(&self, extra: &str) {
        self.name_runner(another_platform().0, extra);
        let cache = self.repo.join("docs/meshwork/.cache/runners.toml");
        let sierra = std::fs::read_to_string(&cache).unwrap();
        let tango = sierra
            .replace("name = \"sierra\"", "name = \"tango\"")
            .replace(&self.state.display().to_string(), &self.second.display().to_string())
            .replace(extra, "");
        std::fs::write(&cache, format!("{sierra}\n{tango}")).unwrap();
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
        calls_of(&self.state)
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
    let names_both = |err: &str| {
        err.contains(&format!("describes itself as {upgraded},"))
            && err.contains(&format!("record says {description} "))
    };
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(names_both(&err), "names both: {err}");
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

    // A wrong record is never routed around: with a second box that
    // satisfies and is up, the close is refused all the same, and the
    // second box is not asked.
    let clone = RunnerClone::new();
    clone.name_two("");
    std::fs::write(clone.state.join("description"), format!("{upgraded}\n")).unwrap();
    let id = clone.add(&format!("run on={need} cargo test b::"));
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(names_both(&err), "{err}");
    assert_eq!(calls_of(&clone.second), "", "routed around a wrong record: {err}");
}

/// What is not a description is no answer to route around either. A box
/// that prints a login banner, or nothing, with a second box that
/// satisfies and is up: the close is refused naming the first, and the
/// second is never asked. Read as a box that is down, an ssh banner would
/// send the build to the next runner, or to the machine.
#[test]
fn runner_garbage_is_refused_and_never_routed_around() {
    let need = another_platform().1;
    for (garbage, printed) in [("Welcome to the box\nubuntu\n", "Welcome to the box"), ("", "\"\"")] {
        let clone = RunnerClone::new();
        clone.name_two("");
        std::fs::write(clone.state.join("description"), garbage).unwrap();
        let id = clone.add(&format!("run on={need} cargo test a::"));
        for verb in ["verify", "close"] {
            let err = stderr_of(&clone.verb(verb, &id).failure());
            assert!(
                err.contains("sierra did not describe itself") && err.contains(printed),
                "{garbage:?}: {err}"
            );
            assert!(!err.contains("is down"), "{garbage:?} is not a box that is down: {err}");
        }
        assert_eq!(clone.calls(), "describe\ndescribe\n", "{garbage:?}: no run was asked for");
        assert_eq!(calls_of(&clone.second), "", "{garbage:?}: routed around");
        assert!(!clone.cargo_record.exists(), "{garbage:?}: built on the machine");
    }
}

/// `--json` says where a pass ran, under the key the surface names: `ran`,
/// the text of the line a session reads. A pass on the machine alone has
/// no such key.
#[test]
fn runner_json_says_where_it_ran() {
    let clone = RunnerClone::new();
    let (description, need) = another_platform();
    let ran = format!("on sierra ({description})");
    let json = |verb: &str, id: &str| -> serde_json::Value {
        let out = meshwork(&clone.repo).env("PATH", &clone.path).args([verb, id, "--json"]).assert();
        serde_json::from_str(&stdout_of(&out.success())).unwrap()
    };
    let away = clone.add(&format!("run on={need} cargo test a::"));
    for verb in ["verify", "close"] {
        let data = json(verb, &away)["data"].clone();
        assert_eq!(data["ran"], serde_json::json!(ran), "{verb}: {data}");
    }
    let here = clone.add(&format!("run on={} cargo test a::", meshwork::runner::here().description.platform));
    for verb in ["verify", "close"] {
        let data = json(verb, &here)["data"].clone();
        assert!(data.get("ran").is_none(), "{verb} ran here alone: {data}");
        assert_eq!(data["verify_exit"], 0, "{verb}: {data}");
    }
}

/// MW-E7: a runner that is down is passed over for the next that
/// satisfies the `run`, in the file's order with the machine last, and
/// the close says so as it happens. Down is a command that cannot be
/// started or a `describe` that fails: the box is asked what it is and
/// nothing more, once for the whole verify. Only when no runner that
/// satisfies is up does the verify fail, naming each one and why. The
/// machine is a runner like the others, so a `run` that asks for no
/// platform ends on it when every box is down; one that asks for another
/// platform never does. Narrowed to one runner that is down, it fails.
#[test]
fn runner_passes_over_a_box_that_is_down() {
    let clone = RunnerClone::new();
    clone.name_two("");
    let (description, need) = another_platform();
    let forget_calls = || {
        let _ = std::fs::remove_file(clone.state.join("calls"));
        let _ = std::fs::remove_file(clone.second.join("calls"));
    };
    std::fs::write(clone.state.join("down"), "").unwrap();

    let id = clone.add(&format!("run on={need} cargo test a::"));
    let closed = clone.verb("close", &id).success();
    let said = stderr_of(&closed);
    assert!(
        said.contains("sierra is down") && said.contains("Connection refused"),
        "says which box was passed over and why: {said}"
    );
    assert!(
        clone.done_line(&id).ends_with(&format!(" on tango ({description})")),
        "{}",
        clone.done_line(&id)
    );
    assert_eq!(clone.calls(), "describe\n", "sierra was asked what it is, no more");
    assert_eq!(calls_of(&clone.second), "describe\nrun\n");
    assert!(!clone.cargo_record.exists(), "nothing was built on the machine");

    // Two runs in one verify: the box found down is not asked again.
    forget_calls();
    let id = clone.add(&format!(
        "all(run on={need} cargo test a::, run on={need} cargo test b::)"
    ));
    clone.verb("close", &id).success();
    assert_eq!(clone.calls(), "describe\n");
    assert_eq!(calls_of(&clone.second), "describe\nrun\ndescribe\nrun\n");

    // A command that cannot be started is down as well.
    forget_calls();
    std::fs::remove_file(clone.state.join("down")).unwrap();
    let cache = clone.repo.join("docs/meshwork/.cache/runners.toml");
    let whole = std::fs::read_to_string(&cache).unwrap();
    std::fs::write(&cache, whole.replacen("tests/bin/runner", "tests/bin/no-such-runner", 1)).unwrap();
    let id = clone.add(&format!("run on={need} cargo test c::"));
    let closed = clone.verb("close", &id).success();
    assert!(stderr_of(&closed).contains("sierra is down"), "{}", stderr_of(&closed));
    assert_eq!(calls_of(&clone.second), "describe\nrun\n");
    std::fs::write(&cache, whole).unwrap();

    // Every box that satisfies is down: the verify fails, naming each, and
    // work that asks for another platform is never built here.
    forget_calls();
    std::fs::write(clone.state.join("down"), "").unwrap();
    std::fs::write(clone.second.join("down"), "").unwrap();
    let id = clone.add(&format!("run on={need} cargo test d::"));
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("no runner that satisfies it is up"), "{err}");
    assert!(err.contains("sierra") && err.contains("tango"), "names each: {err}");
    assert!(!clone.cargo_record.exists(), "built on the machine: {err}");
    let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
    assert!(text.contains("status: open"), "{text}");

    // A run that asks for no platform is satisfied by the machine too, so
    // with every box down it ends there, and its done line is a local one.
    let id = clone.add("run cargo test here::");
    let closed = clone.verb("close", &id).success();
    let said = stderr_of(&closed);
    assert!(said.contains("sierra is down") && said.contains("tango is down"), "{said}");
    assert_eq!(
        std::fs::read_to_string(&clone.cargo_record).unwrap().trim(),
        "test here::"
    );
    assert!(!clone.done_line(&id).contains(" on "), "{}", clone.done_line(&id));

    // Narrowed to one runner, and that one down: there is no next.
    std::fs::remove_file(&clone.cargo_record).unwrap();
    let id = clone.add("run cargo test only::");
    let narrowed = meshwork(&clone.repo)
        .env("PATH", &clone.path)
        .env("MESHWORK_RUNNER", "sierra")
        .args(["close", &id])
        .assert()
        .failure();
    assert!(stderr_of(&narrowed).contains("sierra"), "{}", stderr_of(&narrowed));
    assert!(!clone.cargo_record.exists(), "a narrowed run was built here");
}

/// MW-E7: once a `run` has started on a runner, its verdict is final. A
/// run that fails there, or passes the runner's own timeout, fails the
/// verify, and it is never tried on the next runner or on the machine: a
/// test that fails on one box and passes on another is not a pass.
#[test]
fn runner_failure_is_never_retried_elsewhere() {
    let clone = RunnerClone::new();
    clone.name_two("");
    // No platform is asked for: sierra, tango and the machine all satisfy.
    let id = clone.add("run cargo test a::");
    let stays_open = |why: &str| {
        let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
        assert!(text.contains("status: open"), "{why}: {text}");
        assert_eq!(calls_of(&clone.second), "", "{why}: tried on the next runner");
        assert!(!clone.cargo_record.exists(), "{why}: built on the machine");
    };

    std::fs::write(clone.state.join("exit"), "101\n").unwrap();
    std::fs::write(clone.state.join("output"), "test a::b ... FAILED\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("FAILED"), "{err}");
    stays_open("the run failed on the box");
    std::fs::remove_file(clone.state.join("exit")).unwrap();
    std::fs::remove_file(clone.state.join("output")).unwrap();

    // The runner's own timeout holds its run, and ends it.
    clone.name_two("timeout = 1\n");
    std::fs::write(clone.state.join("sleep"), "5\n").unwrap();
    let err = stderr_of(&clone.verb("close", &id).failure());
    assert!(err.contains("sierra") && err.contains("timeout after 1"), "{err}");
    stays_open("the run passed its timeout");
}
