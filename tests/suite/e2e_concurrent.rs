// e2e part-file: verbs racing on one store. A writing verb holds the
// store's lock from its read to its write, and every task file is
// replaced by rename, so no write is lost and no reader sees half a file.
// Included by e2e.rs.

/// Run each command on a thread of its own, released together; the
/// outputs come back in the order given.
fn race(cmds: Vec<Command>) -> Vec<std::process::Output> {
    let gate = std::sync::Arc::new(std::sync::Barrier::new(cmds.len()));
    let handles: Vec<_> = cmds
        .into_iter()
        .map(|mut cmd| {
            let gate = gate.clone();
            std::thread::spawn(move || {
                gate.wait();
                cmd.output().unwrap()
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

fn comment_cmd(repo: &Path, id: &str, text: &str) -> Command {
    let mut cmd = meshwork(repo);
    cmd.args(["comment", id, text, "--as", "tester"]);
    cmd
}

/// Thirty comments on one task, and sixty on sixty tasks of one bundle
/// beside readers of that bundle: every writer exits 0 and its comment is
/// in the store, and every reader finds its task.
#[test]
fn concurrent_writes_all_land() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let one = add_id(&repo, &["add", "One file, many writers", "--verify", "true"]);

    let outs = race((0..30).map(|n| comment_cmd(&repo, &one, &format!("note-{n:02}-end"))).collect());
    for out in &outs {
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let text = std::fs::read_to_string(task_file(&repo, &one)).unwrap();
    let missing: Vec<usize> = (0..30).filter(|n| !text.contains(&format!("note-{n:02}-end"))).collect();
    assert!(missing.is_empty(), "comments lost on one file: {missing:?}");

    // One bundle of 120 archived tasks.
    let archive = repo.join("docs/meshwork/archive");
    std::fs::create_dir_all(&archive).unwrap();
    for n in 1..=120 {
        let id = format!("wo-c{n:04}");
        std::fs::write(
            archive.join(format!("{id}-closed-thing-{n}.md")),
            format!(
                "---\nid: {id}\ntitle: Closed thing {n}\nstatus: done\n\
                 verify: exists docs/meshwork/config.toml\n---\nBody {n}.\n\n\
                 ## log\n- 2026-08-01 created\n- 2026-08-02 open\u{2192}done\n"
            ),
        )
        .unwrap();
    }
    meshwork(&repo).args(["lint", "--fix"]).assert().success();
    let bundles: Vec<_> = std::fs::read_dir(&archive).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(bundles.len(), 1, "one bundle holds them all: {bundles:?}");

    let mut cmds = Vec::new();
    for n in 1..=60 {
        cmds.push(comment_cmd(&repo, &format!("wo-c{n:04}"), &format!("bundled-{n:04}-end")));
        if n % 3 == 0 {
            let mut show = meshwork(&repo);
            show.args(["show", &format!("wo-c{:04}", n + 60)]);
            cmds.push(show);
        }
    }
    let outs = race(cmds);
    for out in &outs {
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let text = std::fs::read_to_string(&bundles[0]).unwrap();
    let missing: Vec<usize> =
        (1..=60).filter(|n| !text.contains(&format!("bundled-{n:04}-end"))).collect();
    assert!(missing.is_empty(), "comments lost in the bundle: {missing:?}");
    let left: Vec<_> = std::fs::read_dir(&archive)
        .unwrap()
        .chain(std::fs::read_dir(repo.join("docs/meshwork")).unwrap())
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".tmp"))
        .collect();
    assert!(left.is_empty(), "no temp file is left behind: {left:?}");
}
