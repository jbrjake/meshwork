// e2e part-file: merge scenarios 1–3 (PLAN 0.10; DESIGN §13). Real git,
// two clones of a shared origin, union-attribute merges. Included by e2e.rs.

/// Bare origin + configured clone `a` on branch main. Deterministic HEAD:
/// origin's symbolic-ref is set explicitly so later clones check out main.
fn origin_and_clone_a() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    git(&root, &["init", "--bare", "-q", "origin.git"]);
    git(&root.join("origin.git"), &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(&root, &["clone", "-q", "origin.git", "a"]);
    let a = root.join("a");
    configure_git_user(&a);
    git(&a, &["checkout", "-q", "-b", "main"]);
    (dir, a)
}

fn configure_git_user(repo: &Path) {
    git(repo, &["config", "user.name", "Fixture User"]);
    git(repo, &["config", "user.email", "fixture@example.invalid"]);
}

fn clone_b(root: &Path) -> std::path::PathBuf {
    git(root, &["clone", "-q", "origin.git", "b"]);
    let b = root.join("b");
    configure_git_user(&b);
    b
}

fn commit_push(repo: &Path, msg: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", msg]);
    git(repo, &["push", "-q", "-u", "origin", "main"]);
}

fn commit_only(repo: &Path, msg: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", msg]);
}

fn merge_origin(repo: &Path) {
    git(repo, &["fetch", "-q", "origin"]);
    git(repo, &["merge", "-q", "--no-edit", "origin/main"]);
}

fn append(path: &Path, text: &str) {
    let mut current = std::fs::read_to_string(path).unwrap();
    current.push_str(text);
    std::fs::write(path, current).unwrap();
}

/// `add_id` with environment overrides on the minting call.
fn add_id_env(repo: &Path, env: &[(&str, &str)], args: &[&str]) -> String {
    let mut cmd = meshwork(repo);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.args(args).assert().success();
    stdout_of(&out).lines().next().unwrap().to_string()
}

/// Scenario 1 (MW-I1): two clones create tasks, close tasks, and append
/// comments to the SAME task; merge produces zero conflict markers, both
/// comments survive, lint stays clean.
#[test]
fn merge_concurrent_worktrees() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Shared investigation");
    // Seed the comments section in base so both sides purely append lines.
    append(
        &task_file(&a, &shared),
        "\n## comments\n- 2026-08-04 [jon] baseline note\n",
    );
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    // A: create + close a task, comment on the shared one.
    let a_task = add_task(&a, "A side work");
    meshwork(&a).args(["close", &a_task]).assert().success();
    append(
        &task_file(&a, &shared),
        "- 2026-08-04 [claude/aaaa1111] observed the cliff on branch A\n",
    );
    commit_push(&a, "a work");

    // B: create a task, comment on the same shared task.
    let b_task = add_task(&b, "B side work");
    append(
        &task_file(&b, &shared),
        "- 2026-08-04 [claude/bbbb2222] measured baseline on branch B\n",
    );
    commit_only(&b, "b work");
    merge_origin(&b);

    let merged = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    assert!(!merged.contains("<<<<<<<"), "no conflict markers:\n{merged}");
    assert!(merged.contains("observed the cliff on branch A"), "{merged}");
    assert!(merged.contains("measured baseline on branch B"), "{merged}");

    meshwork(&b).arg("lint").assert().success();
    let shown = stdout_of(&meshwork(&b).args(["show", &a_task]).assert().success());
    assert!(shown.contains("done"), "A's close survived the merge");
    meshwork(&b).args(["show", &b_task]).assert().success();
}

/// Scenario 2 (MW-A4): seeded RNG forces the same ID in both clones;
/// lint detects the post-merge duplicate, --fix re-slugs, lint goes clean,
/// and existing references still resolve.
#[test]
fn merge_duplicate_id() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    let dup = stdout_of(
        &meshwork(&a)
            .env("MESHWORK_ID_SEED", "99")
            .args(["add", "Alpha side task", "--verify", "true"])
            .assert()
            .success(),
    )
    .lines()
    .next()
    .unwrap()
    .to_string();
    // A also references its own mint — the reference must survive the fix.
    let referencer = add_id(
        &a,
        &["add", "References dup", "--needs", &dup, "--verify", "true"],
    );
    commit_push(&a, "a mints");

    let dup_b = stdout_of(
        &meshwork(&b)
            .env("MESHWORK_ID_SEED", "99")
            .args(["add", "Zulu side task", "--verify", "true"])
            .assert()
            .success(),
    )
    .lines()
    .next()
    .unwrap()
    .to_string();
    assert_eq!(dup, dup_b, "seeded clones mint the same id (the collision)");
    commit_only(&b, "b mints");
    merge_origin(&b); // different filenames — merges clean, ids now collide

    let lint1 = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint1.contains("duplicate-id"), "{lint1}");

    meshwork(&b).args(["lint", "--fix"]).assert().success();
    meshwork(&b).arg("lint").assert().success();

    // Keeper is the earliest (same created date → filename order): A's
    // "alpha-side-task" file. The reference points at it, as it always did.
    let shown = stdout_of(&meshwork(&b).args(["show", &dup]).assert().success());
    assert!(shown.contains("Alpha side task"), "keeper: {shown}");
    let refshown = stdout_of(&meshwork(&b).args(["show", &referencer]).assert().success());
    assert!(refshown.contains(&dup), "reference intact: {refshown}");

    // Both tasks still exist, now under distinct ids.
    let ids = stdout_of(
        &meshwork(&b)
            .args(["q", "SELECT count(DISTINCT id) FROM tasks"])
            .assert()
            .success(),
    );
    assert!(ids.contains('3'), "{ids}");
}

/// Scenario 3 (MW-I2): both clones edit the same status line; union merge
/// turns it into a duplicate key; the row surfaces as invalid — never
/// silently dropped — and lint --fix repairs it.
#[test]
fn merge_union_poison() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Contested task");
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    meshwork(&a).args(["start", &shared]).assert().success();
    commit_push(&a, "a starts");

    meshwork(&b)
        .args(["block", &shared, "--reason", "waiting for repro data"])
        .assert()
        .success();
    commit_only(&b, "b blocks");
    merge_origin(&b);

    // Poisoned: duplicate status key → strict parse rejects → invalid row.
    let q_out = stdout_of(
        &meshwork(&b)
            .args(["q", "SELECT id, status FROM tasks WHERE status='invalid'"])
            .assert()
            .success(),
    );
    assert!(q_out.contains(&shared), "invalid row visible: {q_out}");
    let lint1 = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint1.contains("duplicate-key"), "{lint1}");

    meshwork(&b).args(["lint", "--fix"]).assert().success();
    meshwork(&b).arg("lint").assert().success();

    let repaired = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    let fm = repaired.split("\n---").next().unwrap();
    assert_eq!(fm.matches("\nstatus:").count(), 1, "one status line:\n{repaired}");
    assert!(repaired.contains("open→doing"), "A's log entry survives");
    assert!(repaired.contains("open→blocked"), "B's log entry survives");
    assert!(repaired.contains("lint --fix"), "repair is logged");
}

/// mw-efmgn6b: when union merge duplicates `status:`, `--fix` derives the
/// true value by replaying the `## log` — the latest transition wins —
/// instead of keeping whichever side's line happened to land first, which
/// silently loses a transition.
#[test]
fn merge_union_poison_status_from_log() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Contested status");
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    // B moves first (doing, 09:00); A moves later (blocked, 11:00). The
    // merge runs in B, so B's earlier status line is the union's first
    // occurrence — first-value repair would resurrect `doing` and lose
    // A's later transition. The log tail knows better.
    meshwork(&b)
        .env("MESHWORK_TODAY", "2026-08-18T09:00Z")
        .args(["start", &shared])
        .assert()
        .success();
    commit_only(&b, "b starts");

    meshwork(&a)
        .env("MESHWORK_TODAY", "2026-08-18T11:00Z")
        .args(["block", &shared, "--reason", "vendor fix pending"])
        .assert()
        .success();
    commit_push(&a, "a blocks");
    merge_origin(&b);

    let lint1 = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint1.contains("duplicate-key"), "{lint1}");
    meshwork(&b).args(["lint", "--fix"]).assert().success();
    meshwork(&b).arg("lint").assert().success();

    let repaired = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    let fm = repaired.split("\n---").next().unwrap();
    assert_eq!(fm.matches("\nstatus:").count(), 1, "one status line:\n{repaired}");
    assert!(
        fm.contains("status: blocked"),
        "status must come from the log tail (A's later transition), \
         not first occurrence:\n{repaired}"
    );
    assert!(
        fm.contains("vendor fix pending"),
        "blocked reason survives:\n{repaired}"
    );
    assert!(
        repaired.contains("from the log tail"),
        "derivation is logged:\n{repaired}"
    );
}

/// Post-merge both duplicates carry the id, so an inbound edge names the
/// id and not a side; git history places it — a reference belongs to the
/// side whose file was in the tree at the commit that introduced it. The
/// side with fewer references so placed is re-slugged and its references
/// are rewritten to the new id. Here A's side is older (the created/
/// file-name rule would keep it) but B's clone authored two of the three
/// references, so B keeps the id and A's one referencer follows A's new id.
#[test]
fn duplicate_id_fix_reslugs_fewer_inbound() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    let dup = add_id_env(
        &a,
        &[
            ("MESHWORK_ID_SEED", "99"),
            ("MESHWORK_TODAY", "2026-10-01T09:00Z"),
        ],
        &["add", "Alpha side task", "--verify", "true"],
    );
    let ref_a = add_id(
        &a,
        &["add", "A references dup", "--needs", &dup, "--verify", "true"],
    );
    commit_push(&a, "a mints and references");

    let dup_b = add_id_env(
        &b,
        &[
            ("MESHWORK_ID_SEED", "99"),
            ("MESHWORK_TODAY", "2026-10-02T09:00Z"),
        ],
        &["add", "Zulu side task", "--verify", "true"],
    );
    assert_eq!(dup, dup_b, "seeded clones mint the same id (the collision)");
    let ref_b1 = add_id(
        &b,
        &["add", "B needs dup", "--needs", &dup, "--verify", "true"],
    );
    let ref_b2 = add_id(
        &b,
        &["add", "B relates dup", "--relates", &dup, "--verify", "true"],
    );
    commit_only(&b, "b mints and references twice");
    merge_origin(&b);

    let lint1 = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint1.contains("duplicate-id"), "{lint1}");

    meshwork(&b).args(["lint", "--fix"]).assert().success();
    let lint2 = stdout_of(&meshwork(&b).arg("lint").assert().success());
    assert!(
        !lint2.contains("implicit-edge"),
        "the repair's own log lines are not edgeless mentions:\n{lint2}"
    );

    // B's side had more references by history: it keeps the id.
    let shown = stdout_of(&meshwork(&b).args(["show", &dup]).assert().success());
    assert!(shown.contains("Zulu side task"), "keeper: {shown}");

    // A's side was re-slugged, and A's referencer now names the new id.
    let alpha_id = stdout_of(
        &meshwork(&b)
            .args(["q", "SELECT id FROM tasks WHERE title = 'Alpha side task'"])
            .assert()
            .success(),
    );
    let alias = dup.split('-').next().unwrap();
    let alpha_id = alpha_id
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with(&format!("{alias}-")))
        .expect("alpha id row")
        .to_string();
    assert_ne!(alpha_id, dup, "the alpha side lost the id:\n{alpha_id}");
    let ref_a_text = std::fs::read_to_string(task_file(&b, &ref_a)).unwrap();
    assert!(
        ref_a_text.contains(&format!("needs: [{alpha_id}]")),
        "A's reference follows the re-slugged side:\n{ref_a_text}"
    );
    assert!(
        ref_a_text.contains("lint --fix") && ref_a_text.contains(&dup),
        "the rewrite is logged on the referencer:\n{ref_a_text}"
    );

    // B's references are untouched: they meant the keeper.
    for r in [&ref_b1, &ref_b2] {
        let text = std::fs::read_to_string(task_file(&b, r)).unwrap();
        assert!(text.contains(&dup), "B's reference intact:\n{text}");
        assert!(!text.contains(&alpha_id), "B's reference not rewritten:\n{text}");
    }
    let ids = stdout_of(
        &meshwork(&b)
            .args(["q", "SELECT count(DISTINCT id) FROM tasks"])
            .assert()
            .success(),
    );
    assert!(ids.contains('5'), "{ids}");
}

/// The reproduced case: a hand copy of a committed task, never committed,
/// with an older `created:`. Neither side has references, so the history
/// tie-break decides — a file git has never seen loses to one it has —
/// and the original keeps the id it was approved under.
#[test]
fn duplicate_id_fix_untracked_copy_loses() {
    let (_dir, repo) = git_repo("solo");
    init_store(&repo);
    let id = add_id_env(
        &repo,
        &[("MESHWORK_TODAY", "2026-10-02T09:00Z")],
        &["add", "Original task", "--verify", "true"],
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "original"]);

    let original = task_file(&repo, &id);
    let copy = original.with_file_name(format!("{id}-hand-copy.md"));
    let text = std::fs::read_to_string(&original).unwrap();
    std::fs::write(
        &copy,
        text.replace("created: 2026-10-02T09:00Z", "created: 2026-09-01T09:00Z"),
    )
    .unwrap();

    let lint1 = stdout_of(&meshwork(&repo).arg("lint").assert().code(1));
    assert!(lint1.contains("duplicate-id"), "{lint1}");
    meshwork(&repo).args(["lint", "--fix"]).assert().success();
    meshwork(&repo).arg("lint").assert().success();

    let kept = std::fs::read_to_string(&original).expect("the committed file stays");
    assert!(kept.contains(&format!("id: {id}\n")), "original keeps the id:\n{kept}");
    assert!(!copy.exists(), "the copy was re-slugged away from {}", copy.display());
    let reslugged: Vec<_> = std::fs::read_dir(original.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with("-hand-copy.md"))
        .collect();
    assert_eq!(reslugged.len(), 1, "one re-slugged copy: {reslugged:?}");
    assert!(!reslugged[0].starts_with(&id), "the copy carries a new id: {reslugged:?}");
}

/// A hand copy whose file name does not carry the id (`new-task.md`) is
/// re-slugged like any other: the store holds two tasks afterwards, the
/// copy under a fresh id in a file named for that id. The repair never
/// removes the path it has just written.
#[test]
fn fix_keeps_a_duplicate_named_without_its_id() {
    let (_dir, repo) = git_repo("solo");
    init_store(&repo);
    let id = add_id(&repo, &["add", "Original task", "--verify", "true"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "original"]);

    let original = task_file(&repo, &id);
    let copy = original.with_file_name("new-task.md");
    let text = std::fs::read_to_string(&original).unwrap();
    std::fs::write(&copy, text.replace("Original task", "Copied by hand")).unwrap();

    meshwork(&repo).args(["lint", "--fix"]).assert().success();
    meshwork(&repo).arg("lint").assert().success();

    let names: Vec<_> = std::fs::read_dir(original.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with("-new-task.md"))
        .collect();
    assert_eq!(names.len(), 1, "the copy survives under a new name: {names:?}");
    let new_id = names[0].trim_end_matches("-new-task.md");
    assert_ne!(new_id, id);
    let kept = std::fs::read_to_string(original.with_file_name(&names[0])).unwrap();
    assert!(kept.contains(&format!("id: {new_id}\n")), "{kept}");
    assert!(kept.contains("Copied by hand"), "{kept}");
    assert!(!copy.exists(), "the id-less name is gone");
    let shown = stdout_of(&meshwork(&repo).args(["show", new_id]).assert().success());
    assert!(shown.contains("Copied by hand"), "{shown}");
    meshwork(&repo).args(["show", &id]).assert().success();
}

/// Two clones each run `set` on one task: one adds a docs link, the other
/// sets a category and adds a different link. Neither side touches a line
/// the other wrote, so git merges without a conflict. The category is
/// written ahead of the list, so the link the other side wrote cannot land
/// under it: both sides' `docs:` lines survive as a duplicate key, lint
/// fails on it, and the category reads as it was set.
#[test]
fn union_merge_of_two_sets_is_loud() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Contested fields");
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    meshwork(&a)
        .args(["set", &shared, "--docs", "README.md"])
        .assert()
        .success();
    commit_push(&a, "a links");

    meshwork(&b)
        .args(["set", &shared, "--cat", "engine/doors", "--docs", "docs/other.md"])
        .assert()
        .success();
    commit_only(&b, "b files and links");
    merge_origin(&b);

    let merged = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    assert!(
        merged.contains("\ncategory: engine/doors\ndocs:\n"),
        "the category is its own line, ahead of the list:\n{merged}"
    );
    assert!(merged.contains("  - README.md\n"), "A's link:\n{merged}");
    assert!(merged.contains("  - docs/other.md\n"), "B's link:\n{merged}");
    let lint = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint.contains("duplicate-key"), "{lint}\n{merged}");

    // The repair keeps what both sides linked.
    meshwork(&b).args(["lint", "--fix"]).assert().success();
    meshwork(&b).arg("lint").assert().success();
    let shown = stdout_of(&meshwork(&b).args(["show", &shared]).assert().success());
    for want in ["category: engine/doors", "doc: README.md", "doc: docs/other.md"] {
        assert!(shown.contains(want), "{want}:\n{shown}");
    }
}

/// One clone refreshes a handoff that ends the frontmatter while the other
/// sets a key the task did not have. The new key is written ahead of the
/// block, so the two edits are apart and the merge is what both meant: no
/// line of the handoff becomes the tail of the new key.
#[test]
fn union_merge_keeps_a_new_key_out_of_a_refreshed_handoff() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Handed on");
    meshwork(&a)
        .args(["set", &shared, "--handoff", "Start at the door check."])
        .assert()
        .success();
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    meshwork(&a)
        .args(["set", &shared, "--handoff", "The door check is done."])
        .assert()
        .success();
    commit_push(&a, "a hands on");

    meshwork(&b)
        .args(["set", &shared, "--cat", "engine/doors"])
        .assert()
        .success();
    commit_only(&b, "b files");
    merge_origin(&b);

    let merged = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    meshwork(&b).arg("lint").assert().success();
    let rows = stdout_of(
        &meshwork(&b)
            .args(["q", "--json", "SELECT category, handoff FROM tasks"])
            .assert()
            .success(),
    );
    assert!(rows.contains(r#""engine/doors","The door check is done."#), "{rows}\n{merged}");
}

/// A duplicated key that owns lines is repaired with them. The items of a
/// second list go under the first, so neither side's link is lost; any
/// other second block goes whole, so none of its lines is left to be read
/// as the tail of the key above it.
#[test]
fn fix_drops_a_duplicated_block_whole() {
    let (_dir, repo) = git_repo("solo");
    init_store(&repo);
    std::fs::create_dir_all(repo.join("docs")).unwrap();
    for file in ["README.md", "docs/a.md", "docs/other.md"] {
        std::fs::write(repo.join(file), "# x\n").unwrap();
    }
    let id = add_id(&repo, &["add", "Twice merged", "--verify", "exists README.md"]);
    let path = task_file(&repo, &id);
    let text = std::fs::read_to_string(&path).unwrap();
    let merged = "\ndocs:\n  - docs/a.md\nseq: 5\ndocs:\n  - docs/a.md\n  - docs/other.md\n\
                  handoff: |\n  first brief\nhandoff: |\n  second brief\n  and more\n---\n";
    std::fs::write(&path, text.replacen("\n---\n", merged, 1)).unwrap();

    let lint = stdout_of(&meshwork(&repo).arg("lint").assert().code(1));
    assert!(lint.contains("duplicate-key"), "{lint}");
    meshwork(&repo).args(["lint", "--fix"]).assert().success();
    meshwork(&repo).arg("lint").assert().success();

    let fixed = std::fs::read_to_string(&path).unwrap();
    assert!(
        fixed.contains(
            "\ndocs:\n  - docs/a.md\n  - docs/other.md\nseq: 5\nhandoff: |\n  first brief\n---\n"
        ),
        "{fixed}"
    );
    assert!(fixed.contains("verify: exists README.md\n"), "{fixed}");
    assert!(!fixed.contains("second brief"), "{fixed}");
    assert!(
        fixed.contains("lint --fix: joined 1 item of duplicate `docs:` to the first list"),
        "{fixed}"
    );
    assert!(
        fixed.contains("lint --fix: dropped duplicate `handoff: |` and its 2 lines"),
        "{fixed}"
    );
}

/// Two clones each write a handoff on one task. The key line carries the
/// stamp and the author of the write, so the two sides' lines differ and
/// the merge leaves both blocks under a duplicate key: lint fails on it
/// and the repair keeps one brief whole, never the two run together.
#[test]
fn union_merge_of_two_handoffs_is_loud() {
    let (dir, a) = origin_and_clone_a();
    init_store(&a);
    let shared = add_task(&a, "Handed on twice");
    commit_push(&a, "base");
    let b = clone_b(dir.path());

    let hand = |repo: &Path, who: &str, brief: &str| {
        meshwork(repo)
            .env("MESHWORK_AUTHOR", who)
            .env("MESHWORK_TODAY", "2026-08-18T09:00Z")
            .args(["set", &shared, "--handoff", brief])
            .assert()
            .success();
    };
    hand(&a, "claude (aaaa1111)", "Start at the door check.");
    commit_push(&a, "a hands on");
    hand(&b, "claude (bbbb2222)", "Start at the hinge.");
    commit_only(&b, "b hands on");
    merge_origin(&b);

    let merged = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    assert!(
        merged.contains("\nhandoff: | # 2026-08-18T09:00Z claude (aaaa1111)\n  Start at the door check.\n"),
        "{merged}"
    );
    assert!(
        merged.contains("\nhandoff: | # 2026-08-18T09:00Z claude (bbbb2222)\n  Start at the hinge.\n"),
        "{merged}"
    );
    let lint = stdout_of(&meshwork(&b).arg("lint").assert().code(1));
    assert!(lint.contains("duplicate-key"), "{lint}\n{merged}");

    meshwork(&b).args(["lint", "--fix"]).assert().success();
    meshwork(&b).arg("lint").assert().success();
    let fixed = std::fs::read_to_string(task_file(&b, &shared)).unwrap();
    let fm = fixed.split("\n---").next().unwrap();
    assert_eq!(fm.matches("\nhandoff:").count(), 1, "{fixed}");
    assert_eq!(fm.matches("Start at the").count(), 1, "one brief, whole:\n{fixed}");
    assert!(fixed.contains("lint --fix: dropped duplicate `handoff: | # "), "{fixed}");
}
