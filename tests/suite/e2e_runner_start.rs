// `e2e::start_says_when_the_red_check_ran_nothing_*` (DESIGN §12b
// Runners): `start` red-checks a verify to see it red before the work
// begins. With runners there are ways for the check to end with nothing
// run, and a check that ran nothing has seen nothing: it says so, in the
// words `verify` refuses with, and the task starts all the same.

const RAN_NOTHING: &str = "red-check ran nothing";

/// A stub box with `file` in its state directory.
fn stub_with(file: &str, text: &str) -> RunnerClone {
    let clone = RunnerClone::new();
    std::fs::write(clone.state.join(file), text).unwrap();
    clone
}

/// What `start` says on stderr for a fresh task whose `run` only the stub
/// box satisfies. `only` is a `MESHWORK_RUNNER`.
fn start_says(clone: &RunnerClone, only: Option<&str>) -> String {
    let id = clone.add(&format!("run on={} cargo test a::", another_platform().1));
    let mut start = meshwork(&clone.repo);
    start.env("PATH", &clone.path).args(["start", &id]);
    if let Some(name) = only {
        start.env("MESHWORK_RUNNER", name);
    }
    let started = start.assert().success();
    let text = std::fs::read_to_string(task_file(&clone.repo, &id)).unwrap();
    assert!(text.contains("status: doing"), "the task starts all the same: {text}");
    stderr_of(&started)
}

/// The one runner that satisfies is down. No other was up to pass it over
/// for, and no note says one was.
#[test]
fn start_says_when_the_red_check_ran_nothing_for_a_runner_that_is_down() {
    let said = start_says(&stub_with("down", ""), None);
    assert!(said.contains(RAN_NOTHING), "{said}");
    assert!(said.contains("no runner that satisfies it is up") && said.contains("sierra"), "{said}");
    assert!(!said.contains("passed over"), "nothing was up to pass it over for: {said}");
}

/// The runner answers with a description the clone's file does not record.
#[test]
fn start_says_when_the_red_check_ran_nothing_for_a_description_that_differs() {
    let clone = stub_with("description", &format!("{}.9\n", another_platform().0));
    let said = start_says(&clone, None);
    assert!(said.contains(RAN_NOTHING), "{said}");
    assert!(said.contains("describes itself as") && said.contains("this clone's record says"), "{said}");
}

/// The runner never answers what it is. The verify did not start, so
/// nothing about it ran long, and the advice to scope it is not given.
#[test]
fn start_says_when_the_red_check_ran_nothing_for_a_runner_that_never_answers() {
    let clone = stub_with("mute", "5\n");
    clone.name_runner(another_platform().0, "timeout = 1\n");
    let said = start_says(&clone, None);
    assert!(said.contains(RAN_NOTHING) && said.contains("timeout after 1"), "{said}");
    assert!(!said.contains("did not finish") && !said.contains("scope it"), "{said}");
}

/// The session was held to a runner the clone does not have.
#[test]
fn start_says_when_the_red_check_ran_nothing_for_a_runner_the_clone_lacks() {
    let said = start_says(&RunnerClone::new(), Some("nosuch"));
    assert!(said.contains(RAN_NOTHING), "{said}");
    assert!(said.contains("MESHWORK_RUNNER=nosuch names no runner"), "{said}");
}

/// Only then. A run that started and failed is a verify seen red, which is
/// what the check is for, and nothing is said of it. A run that passed its
/// clock did start: the warning gives the clock it passed, the runner's
/// own, as the line before the check did.
#[test]
fn start_says_when_the_red_check_ran_nothing_and_only_then() {
    let failed = stub_with("exit", "101\n");
    std::fs::write(failed.state.join("output"), "test a::b ... FAILED\n").unwrap();
    let said = start_says(&failed, None);
    assert_eq!(failed.calls(), "describe\nrun\n", "it ran");
    assert!(!said.contains(RAN_NOTHING) && !said.contains("warning"), "{said}");

    let slow = stub_with("sleep", "5\n");
    slow.name_runner(another_platform().0, "timeout = 1\n");
    let said = start_says(&slow, None);
    assert!(said.contains("may build; up to 1s"), "{said}");
    assert!(said.contains("did not finish within 1s"), "{said}");
    assert!(!said.contains(RAN_NOTHING), "{said}");
}

/// A runner that is down is passed over for the next, and the note names
/// the one it is passed over for.
#[test]
fn start_names_the_runner_a_down_one_is_passed_over_for() {
    let clone = stub_with("down", "");
    clone.name_two("");
    let said = start_says(&clone, None);
    assert!(said.contains("sierra is down") && said.contains("passed over for tango"), "{said}");
    assert_eq!(calls_of(&clone.second), "describe\nrun\n", "tango took the run");
}
