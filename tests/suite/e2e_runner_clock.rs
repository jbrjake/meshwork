// `e2e::runner_clock_*` (DESIGN §12b Runners): a run's clock bounds the
// verb, and what a run started ends with it. A runner's command is a
// wrapper — a script, an ssh — so the process the binary spawned is seldom
// the one doing the work, and seldom the only one holding its output.

/// Is the process the stub started for `linger` or `wrap` still running?
fn stub_child_alive(state: &std::path::Path) -> bool {
    let pid = std::fs::read_to_string(state.join("child")).unwrap_or_default();
    let pid = pid.trim();
    !pid.is_empty()
        && std::process::Command::new("kill")
            .args(["-0", pid])
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
}

/// End what a test's stub left running, whatever the test found.
fn reap_stub_child(state: &std::path::Path) {
    if let Ok(pid) = std::fs::read_to_string(state.join("child")) {
        let _ = std::process::Command::new("kill")
            .args(["-KILL", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Wait for `done`, a few seconds at most.
fn soon(done: impl Fn() -> bool) -> bool {
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(5) {
        if done() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    done()
}

/// A run that has answered and exited is over, though a process it left
/// behind still holds its output open: an ssh master kept for the next
/// call, a build daemon. The verdict is the run's, read from what it
/// wrote, and the verb does not wait for the pipe to close.
#[test]
fn runner_clock_does_not_wait_on_a_held_pipe() {
    let clone = RunnerClone::new();
    let id = clone.add(&format!("run on={} cargo test a::", another_platform().1));
    std::fs::write(clone.state.join("linger"), "20\n").unwrap();

    let started = std::time::Instant::now();
    let closed = clone.verb("close", &id);
    let took = started.elapsed();
    let held = stub_child_alive(&clone.state);
    reap_stub_child(&clone.state);

    let out = stdout_of(&closed.success());
    assert!(out.contains("ran on sierra"), "{out}");
    assert!(held, "the stub's process was still holding the pipe");
    assert!(
        took < std::time::Duration::from_secs(10),
        "the close waited on the pipe: {took:?}"
    );
}

/// A run that passes its clock is ended whole. The stub's `run` waits on a
/// child, as a wrapper waits on the build it started; the timeout kills
/// both, so no build carries on after the close was refused.
#[test]
fn runner_clock_ends_what_the_run_started() {
    let clone = RunnerClone::new();
    let id = clone.add(&format!("run on={} cargo test a::", another_platform().1));
    clone.name_runner(another_platform().0, "timeout = 1\n");
    std::fs::write(clone.state.join("wrap"), "30\n").unwrap();

    let err = stderr_of(&clone.verb("close", &id).failure());
    let gone = soon(|| !stub_child_alive(&clone.state));
    reap_stub_child(&clone.state);
    assert!(err.contains("timeout after 1"), "{err}");
    assert!(
        clone.state.join("child").exists(),
        "the stub started its child"
    );
    assert!(gone, "the run's child outlived the timeout");
}

/// An interrupt ends what the run started too. The run is in a process
/// group of its own, where the terminal's interrupt does not reach it, so
/// the binary passes the signal on before it dies of it.
#[test]
fn runner_clock_an_interrupt_ends_what_the_run_started() {
    let clone = RunnerClone::new();
    let id = clone.add(&format!("run on={} cargo test a::", another_platform().1));
    std::fs::write(clone.state.join("wrap"), "30\n").unwrap();

    let mut closing = std::process::Command::new(assert_cmd::cargo::cargo_bin("meshwork"))
        .current_dir(&clone.repo)
        .env("MESHWORK_TRUST", "1")
        .env("HOME", &clone.repo)
        .env("PATH", &clone.path)
        .env_remove("MESHWORK_PORTFOLIO")
        .env_remove("MESHWORK_AUTHOR")
        .env_remove("MESHWORK_RUNNER")
        .args(["close", &id])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = soon(|| stub_child_alive(&clone.state));
    let interrupted = std::process::Command::new("kill")
        .args(["-INT", &closing.id().to_string()])
        .status()
        .unwrap();
    let status = closing.wait().unwrap();
    let gone = soon(|| !stub_child_alive(&clone.state));
    reap_stub_child(&clone.state);

    assert!(started, "the run never started its child");
    assert!(interrupted.success());
    assert!(!status.success(), "an interrupted close is no close: {status}");
    assert!(gone, "the run's child outlived the interrupt");
}
