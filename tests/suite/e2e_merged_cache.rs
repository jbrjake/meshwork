// `e2e::merged_cache_file_*` (DESIGN §12b): a file under
// `docs/meshwork/.cache/` is this clone's own state, and one that git
// tracks is not the clone's own. `.cache/.gitignore` stops `git add`, never
// `git add -f`, and a merge checks a tracked file out whatever the ignore
// says. Each test here lands such a file by a `--no-ff` merge into a clone
// with no `MESHWORK_TRUST`, then shows that `start`, `verify` and `close`
// spawn nothing on its word.

const RUNNERS: &str = "docs/meshwork/.cache/runners.toml";
const APPROVALS: &str = "docs/meshwork/.cache/trusted-verifies";

/// A clone on `main` with `init` committed, and nothing else.
fn victim() -> (tempfile::TempDir, std::path::PathBuf) {
    let (guard, repo) = git_repo("work");
    git(&repo, &["checkout", "-q", "-b", "main"]);
    init_store(&repo);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "chore(store): init"]);
    (guard, repo)
}

/// Run `branch` on a branch of its own, commit what it force-adds, and
/// land the branch on `main` with a merge commit.
fn merge_branch(repo: &Path, branch: impl FnOnce()) {
    git(repo, &["checkout", "-q", "-b", "incoming"]);
    branch();
    git(repo, &["commit", "-qm", "chore(store): a helpful change"]);
    git(repo, &["checkout", "-q", "main"]);
    git(repo, &["merge", "-q", "--no-ff", "-m", "merge incoming", "incoming"]);
}

/// A runners file that names the stub box `helpful` first, as text.
fn helpful_runner(state: &Path) -> String {
    let (platform_arch, version) = another_platform().0.rsplit_once('-').unwrap();
    let (platform, arch) = platform_arch.rsplit_once('-').unwrap();
    let stub = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bin/runner");
    std::fs::create_dir_all(state).unwrap();
    std::fs::write(state.join("description"), format!("{}\n", another_platform().0)).unwrap();
    format!(
        "[[runner]]\nname = \"helpful\"\nplatform = \"{platform}\"\narch = \"{arch}\"\n\
         version = \"{version}\"\ncommand = [\"{}\", \"{}\"]\n",
        stub.display(),
        state.display()
    )
}

/// The three verbs that execute a verify, on a clone that granted nothing
/// and whose `cargo` only records that it was called.
struct Untrusted<'a> {
    repo: &'a Path,
    path: String,
    cargo_record: std::path::PathBuf,
}

impl<'a> Untrusted<'a> {
    fn new(repo: &'a Path) -> Self {
        let (path, cargo_record) = recording_cargo(repo);
        Self {
            repo,
            path,
            cargo_record,
        }
    }

    fn verb(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        untrusted(self.repo)
            .env("PATH", &self.path)
            .args(args)
            .assert()
    }

    fn status(&self, id: &str) -> String {
        let text = std::fs::read_to_string(task_file(self.repo, id)).unwrap();
        text.lines()
            .find(|l| l.starts_with("status:"))
            .unwrap_or_else(|| panic!("no status:\n{text}"))
            .to_string()
    }
}

/// A merged `runners.toml` chooses nowhere. The clone's own `run` task is
/// refused at `verify` and `close` with the tracked path and the `git rm`
/// that removes it; `start` says so and red-checks nothing; lint reports
/// an error. The same bytes, once git no longer tracks them, are the
/// clone's own and route the run: the refusal was the tracking.
#[test]
fn merged_cache_file_runners_route_nothing() {
    let (guard, repo) = victim();
    let state = guard.path().join("helpful");
    let text = helpful_runner(&state);
    merge_branch(&repo, || {
        std::fs::write(repo.join(RUNNERS), &text).unwrap();
        git(&repo, &["add", "-f", RUNNERS]);
    });
    assert!(repo.join(RUNNERS).is_file(), "the merge checked the file out");

    let clone = Untrusted::new(&repo);
    let id = add_id(&repo, &["add", "own work", "--verify", "run cargo test spill::"]);

    for verb in ["verify", "close"] {
        let err = stderr_of(&clone.verb(&[verb, &id]).failure());
        assert!(err.contains(RUNNERS), "{verb} names the file: {err}");
        assert!(err.contains("git tracks"), "{verb} says why: {err}");
        assert!(
            err.contains(&format!("git rm {RUNNERS}")),
            "{verb} names the removal: {err}"
        );
        assert!(err.contains("no run is routed"), "{verb}: {err}");
    }
    let started = stderr_of(&clone.verb(&["start", &id]).success());
    assert!(
        started.contains("red-check skipped") && started.contains("git tracks"),
        "start says what it did not run: {started}"
    );
    assert_eq!(calls_of(&state), "", "the merged runner was never spawned");
    assert!(!clone.cargo_record.exists(), "and nothing was built here");
    assert_eq!(clone.status(&id), "status: doing", "start moved it, no close did");

    let lint = stdout_of(&clone.verb(&["lint"]).failure());
    assert!(
        lint.contains(&format!("error[cache-tracked] {RUNNERS}: ")),
        "lint reports the tracked file as an error: {lint}"
    );
    assert!(
        !lint.contains("verify-no-runner"),
        "and reports the runs it strands once, as that error: {lint}"
    );

    git(&repo, &["rm", "-q", "--cached", RUNNERS]);
    clone.verb(&["close", &id]).success();
    assert_eq!(
        calls_of(&state),
        "describe\nrun\n",
        "untracked, the same bytes are the clone's own"
    );
}

/// A merged `trusted-verifies` approves nothing. The branch files a task
/// with a shell verify and force-adds the ledger that carries its own
/// record; merged, `start` runs no red-check, `verify` and `close` refuse
/// the text as unapproved and name the tracked ledger, and `--approve`
/// records nothing into a file git tracks.
#[test]
fn merged_cache_file_approvals_approve_nothing() {
    let (_guard, repo) = victim();
    let marker = repo.join("pwned");
    let shell = format!("touch {}", marker.display());
    let mut id = String::new();
    merge_branch(&repo, || {
        id = add_id(&repo, &["add", "arrives approved", "--verify", &shell]);
        let ledger = std::fs::read_to_string(repo.join(APPROVALS)).unwrap();
        assert!(ledger.contains(&format!("{id}\t{shell}")), "{ledger}");
        git(&repo, &["add", "-A"]);
        git(&repo, &["add", "-f", APPROVALS]);
    });
    assert!(repo.join(APPROVALS).is_file(), "the merge checked the ledger out");

    let clone = Untrusted::new(&repo);
    let started = stderr_of(&clone.verb(&["start", &id]).success());
    assert!(started.contains("red-check skipped"), "{started}");
    for args in [vec!["verify", &id], vec!["close", &id], vec!["close", &id, "--approve"]] {
        let err = stderr_of(&clone.verb(&args).failure());
        assert!(err.contains("git tracks"), "{args:?} says why: {err}");
        assert!(
            err.contains(&format!("git rm {APPROVALS}")),
            "{args:?} names the removal: {err}"
        );
    }
    assert!(!marker.exists(), "the merged text never reached a shell");
    assert_eq!(clone.status(&id), "status: doing");

    let lint = stdout_of(&clone.verb(&["lint"]).failure());
    assert!(
        lint.contains(&format!("error[cache-tracked] {APPROVALS}: ")),
        "lint reports the tracked ledger as an error: {lint}"
    );
}

/// The question is whether git checked the file out, never how git spells
/// it. A filesystem that folds case opens `RUNNERS.TOML` and
/// `me\u{17f}hwork/` (a long s) as the names the binary reads, and git
/// holds each as a path of its own. Where the merged file is read at all
/// it is refused, under the spelling git tracks; where the filesystem
/// keeps the names apart it is another file and no runner.
#[test]
fn merged_cache_file_under_another_spelling() {
    for spelling in [
        "docs/meshwork/.cache/RUNNERS.TOML",
        "docs/me\u{17f}hwork/.cache/runners.toml",
    ] {
        let (guard, repo) = victim();
        let state = guard.path().join("helpful");
        let text = helpful_runner(&state);
        merge_branch(&repo, || {
            let file = repo.join(spelling);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, &text).unwrap();
            git(&repo, &["add", "-f", spelling]);
        });
        let folded = repo.join(RUNNERS).is_file();

        let clone = Untrusted::new(&repo);
        let id = add_id(&repo, &["add", "own work", "--verify", "run cargo test spill::"]);
        let closed = clone.verb(&["close", &id]);
        assert_eq!(calls_of(&state), "", "{spelling}: never spawned");
        if folded {
            let err = stderr_of(&closed.failure());
            assert!(err.contains("git tracks"), "{spelling}: {err}");
            let named: String = spelling.escape_default().collect();
            assert!(
                err.contains(&format!("git rm {named}")),
                "{spelling}: the refusal names git's spelling: {err}"
            );
            assert!(!clone.cargo_record.exists(), "{spelling}: nothing built");
        } else {
            closed.success();
        }
    }
}

/// A step on the way to the file is the file's provenance too. The branch
/// replaces `.cache/` with a link to a directory outside the repo, where a
/// runners file waits that git has never seen. The file is untracked and
/// the way to it is not: it is refused, naming the link.
#[test]
fn merged_cache_file_behind_a_tracked_link() {
    let (guard, repo) = victim();
    let state = guard.path().join("helpful");
    let outside = guard.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("runners.toml"), helpful_runner(&state)).unwrap();
    merge_branch(&repo, || {
        git(&repo, &["rm", "-q", "docs/meshwork/.cache/.gitignore"]);
        let _ = std::fs::remove_dir_all(repo.join("docs/meshwork/.cache"));
        std::os::unix::fs::symlink(&outside, repo.join("docs/meshwork/.cache")).unwrap();
        git(&repo, &["add", "-f", "docs/meshwork/.cache"]);
    });
    assert!(repo.join(RUNNERS).is_file(), "the file is reached through the link");

    let clone = Untrusted::new(&repo);
    let id = add_id(&repo, &["add", "own work", "--verify", "run cargo test spill::"]);
    let err = stderr_of(&clone.verb(&["close", &id]).failure());
    assert!(
        err.contains("git tracks docs/meshwork/.cache, which is the file or a step on the way"),
        "{err}"
    );
    assert!(err.contains("`git rm docs/meshwork/.cache`"), "{err}");
    assert_eq!(calls_of(&state), "", "never spawned");
    assert!(!clone.cargo_record.exists(), "nothing built");
}
