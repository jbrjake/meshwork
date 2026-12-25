// mw-4n00yte: a readable lint channel — silence on immutable history, on
// a deliverable that is its own doc, and on edits this clone made itself.
// Part-file of `lint.rs` (include!), so the paths stay `lint::<name>`.

/// A store dir with a config, ready for task files.
fn channel_store() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let mw = root.join("docs/meshwork");
    std::fs::create_dir_all(mw.join("archive")).unwrap();
    std::fs::write(mw.join("config.toml"), "alias = \"zz\"\n").unwrap();
    (dir, root)
}

/// description-size on a terminal task is noise: the file is history,
/// nobody will trim it, and it buries the live findings.
#[test]
fn archived_description_size_silent() {
    let (_dir, root) = channel_store();
    let mw = root.join("docs/meshwork");
    let big = "long design narrative that belongs behind docs: links. ".repeat(60);
    let task = |id: &str, status: &str| {
        format!(
            "---\nid: {id}\ntitle: Oversized\nstatus: {status}\nverify: \"true\"\n---\n{big}\n\n\
             ## log\n- 2026-08-01 created\n- 2026-08-02 open\u{2192}{status}\n"
        )
    };
    std::fs::write(
        mw.join("archive/zz-old1-oversized.md"),
        task("zz-old1", "done"),
    )
    .unwrap();
    std::fs::write(mw.join("zz-big1-oversized.md"), task("zz-big1", "open")).unwrap();
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        !has(&f, Severity::Warning, "description-size", "zz-old1"),
        "history is silent: {f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "description-size", "zz-big1"),
        "live still warns: {f:?}"
    );
}

/// A `docs:` link naming the task's own `exists` deliverable is the work,
/// not a dead link — silent until the file appears; any other absent
/// link still warns.
#[test]
fn doc_missing_exempts_own_deliverable() {
    let (_dir, root) = channel_store();
    std::fs::write(
        root.join("docs/meshwork/zz-own1-report.md"),
        "---\nid: zz-own1\ntitle: Write the report\nstatus: open\n\
         verify: exists docs/report.md\n\
         docs:\n  - docs/report.md\n  - docs/report.md#§-2-findings\n  - docs/other.md\n---\n",
    )
    .unwrap();
    let f = lint_store(&load_repo(&root).unwrap());
    let missing: Vec<&str> = f
        .iter()
        .filter(|x| x.code == "doc-missing")
        .map(|x| x.message.as_str())
        .collect();
    assert!(
        !missing.iter().any(|m| m.contains("docs/report.md")),
        "the deliverable is exempt, anchor or not: {missing:?}"
    );
    assert!(
        missing.iter().any(|m| m.contains("docs/other.md")),
        "an unrelated absent link still warns: {missing:?}"
    );
}

/// A store in a repository, as a clone has it: approvals are read only
/// where git can say it tracks none of them, and the ignore `init` writes
/// is what keeps `add -A` from committing them.
fn clone_store() -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, root) = channel_store();
    crate::common::git(&root, &["init", "-q"]);
    crate::common::git(&root, &["config", "user.name", "Fixture User"]);
    crate::common::git(&root, &["config", "user.email", "fixture@example.invalid"]);
    let cache = root.join("docs/meshwork/.cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join(".gitignore"), "*\n!.gitignore\n").unwrap();
    (dir, root)
}

fn commit_all(root: &std::path::Path, message: &str) {
    crate::common::git(root, &["add", "-A"]);
    crate::common::git(root, &["commit", "-q", "-m", message]);
}

fn changed_since_approval(root: &std::path::Path) -> Vec<String> {
    lint_store(&load_repo(root).unwrap())
        .into_iter()
        .filter(|x| x.code == "verify-changed-since-approval")
        .map(|x| format!("{} {}", x.subject, x.message))
        .collect()
}

/// mw-yyf1bab: a verify edited after this clone approved it is the
/// silent-weakening attack — lint shows approved-vs-current instead of
/// leaving the change to a close-time prompt the operator clicks through.
#[test]
fn verify_changed_since_approval() {
    let (_dir, root) = clone_store();
    let file = root.join("docs/meshwork/zz-chg1-weakened.md");
    let task = |status: &str, verify: &str| {
        format!("---\nid: zz-chg1\ntitle: Weakened\nstatus: {status}\nverify: {verify:?}\n---\n")
    };
    std::fs::write(&file, task("open", "run cargo test real::gate")).unwrap();
    commit_all(&root, "approved text");
    meshwork::trust::record_approval(&root, "zz-chg1", "run cargo test real::gate").unwrap();
    let clean = changed_since_approval(&root);
    assert!(clean.is_empty(), "matching approval stays silent: {clean:?}");

    std::fs::write(&file, task("open", "true")).unwrap();
    commit_all(&root, "weakened");
    let found = changed_since_approval(&root);
    // The diff is the finding: both what was approved and what stands now.
    let [said] = found.as_slice() else {
        panic!("one finding: {found:?}");
    };
    assert!(said.starts_with("zz-chg1 "), "{said}");
    assert!(said.contains("approved: `run cargo test real::gate`"), "{said}");
    assert!(said.contains("now: `true`"), "{said}");

    // Terminal tasks are history — an old approval mismatch is not noise.
    std::fs::write(&file, task("done", "true")).unwrap();
    commit_all(&root, "closed");
    let done = changed_since_approval(&root);
    assert!(done.is_empty(), "terminal tasks stay silent: {done:?}");
}

/// A verify rewritten by hand on this clone — uncommitted in the tree —
/// is not a silent weakening arriving from elsewhere. The finding waits
/// until the differing text arrives by commit; the close gate is untouched.
#[test]
fn verify_changed_since_approval_quiet_when_dirty() {
    let (_dir, root) = clone_store();
    let file = root.join("docs/meshwork/zz-chg2-weakened.md");
    let task = |verify: &str| {
        format!("---\nid: zz-chg2\ntitle: Weakened\nstatus: open\nverify: {verify:?}\n---\n")
    };
    std::fs::write(&file, task("run cargo test real::gate")).unwrap();
    commit_all(&root, "approved text");
    meshwork::trust::record_approval(&root, "zz-chg2", "run cargo test real::gate").unwrap();

    // The hand-edit sits uncommitted: this clone wrote it, no finding.
    std::fs::write(&file, task("true")).unwrap();
    let dirty = changed_since_approval(&root);
    assert!(dirty.is_empty(), "an uncommitted edit is this clone's own: {dirty:?}");

    // Committed, the differing text is an arrival to review.
    commit_all(&root, "weakened");
    let committed = changed_since_approval(&root);
    assert!(
        matches!(committed.as_slice(), [said] if said.starts_with("zz-chg2 ")),
        "{committed:?}"
    );
}

/// A task file under the store dir: frontmatter lines, then a body.
fn write_task(root: &std::path::Path, id: &str, front: &str, body: &str) {
    std::fs::write(
        root.join(format!("docs/meshwork/{id}-t.md")),
        format!("---\nid: {id}\ntitle: {id}\n{front}---\n{body}"),
    )
    .unwrap();
}

/// mw-axhze9m: a live task whose handoff names a closed task is prose
/// about to be trusted past its date — the mentions view says so; a
/// handoff naming live work is fine.
#[test]
fn handoff_cites_closed() {
    let (_dir, root) = channel_store();
    write_task(
        &root,
        "zz-done1",
        "status: done\nverify: \"true\"\n",
        "\n## log\n- 2026-08-01 created\n- 2026-08-02 open\u{2192}done\n",
    );
    write_task(
        &root,
        "zz-live1",
        "status: open\nverify: \"true\"\nhandoff: |\n  Start from zz-done1, it landed the seam.\n",
        "",
    );
    write_task(
        &root,
        "zz-live2",
        "status: open\nverify: \"true\"\nhandoff: |\n  Pair with zz-live1.\n",
        "",
    );
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        has(&f, Severity::Warning, "handoff-cites-closed", "zz-live1"),
        "{f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "handoff-cites-closed", "zz-done1"),
        "names the closed task: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "handoff-cites-closed", "zz-live2"),
        "a live reference is not stale: {f:?}"
    );
}

/// Two live tasks on one seq in one repo is an order nobody chose;
/// terminal tasks and distinct seqs are not collisions.
#[test]
fn seq_collision() {
    let (_dir, root) = channel_store();
    for (id, status, seq) in [
        ("zz-seqa", "open", 10),
        ("zz-seqb", "doing", 10),
        ("zz-seqc", "done", 10),
        ("zz-seqd", "open", 20),
    ] {
        write_task(
            &root,
            id,
            &format!("status: {status}\nverify: \"true\"\nseq: {seq}\n"),
            "",
        );
    }
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        has(&f, Severity::Warning, "seq-collision", "zz-seqa")
            && has(&f, Severity::Warning, "seq-collision", "zz-seqb"),
        "both live holders named: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "seq-collision", "zz-seqc")
            && !has(&f, Severity::Warning, "seq-collision", "zz-seqd"),
        "terminal and distinct seqs are silent: {f:?}"
    );
}

/// The remaining three: a live→live mention with no edge behind it, a
/// discovered-from cycle, and repeated failed closes on a live task.
#[test]
fn views_findings() {
    let (_dir, root) = channel_store();
    write_task(
        &root,
        "zz-impa",
        "status: open\nverify: \"true\"\n",
        "Depends on what zz-impb decides.\n",
    );
    write_task(&root, "zz-impb", "status: open\nverify: \"true\"\n", "");
    write_task(
        &root,
        "zz-impc",
        "status: open\nverify: \"true\"\nrelates: [zz-impb]\n",
        "Sibling of zz-impb.\n",
    );
    write_task(
        &root,
        "zz-cyca",
        "status: open\nverify: \"true\"\ndiscovered-from: zz-cycb\n",
        "",
    );
    write_task(
        &root,
        "zz-cycb",
        "status: open\nverify: \"true\"\ndiscovered-from: zz-cyca\n",
        "",
    );
    write_task(
        &root,
        "zz-cls1",
        "status: open\nverify: \"true\"\n",
        "\n## log\n- 2026-08-01 created\n- 2026-08-02 close attempt \u{2014} verify failed\n\
         - 2026-08-03 close attempt \u{2014} verify failed\n",
    );
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        has(&f, Severity::Warning, "implicit-edge", "zz-impa")
            && has(&f, Severity::Warning, "implicit-edge", "zz-impb"),
        "the edgeless mention, both ends named: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "implicit-edge", "zz-impc"),
        "an edge behind the mention is not implicit: {f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "discovered-cycle", "zz-cyca"),
        "{f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "close-attempts", "zz-cls1"),
        "{f:?}"
    );
}

/// mw-xb9prd6: a `contains` (or legacy grep) whose target is the task's
/// own file is satisfiable by whoever writes the file — unless the
/// pattern is the date-first director marker only an appended line can
/// match. A lexical heuristic, and it says so.
#[test]
fn verify_self_satisfying() {
    let (_dir, root) = channel_store();
    write_task(
        &root,
        "zz-self1",
        "status: open\nverify: contains docs/meshwork/zz-self1-t.md shipped\n",
        "",
    );
    write_task(
        &root,
        "zz-self2",
        "status: open\nverify: grep -q shipped docs/meshwork/zz-self2-t.md\n",
        "",
    );
    write_task(
        &root,
        "zz-self3",
        "status: open\nverify: contains docs/meshwork/zz-self3-t.md /^- 2026-/\n",
        "",
    );
    write_task(
        &root,
        "zz-self4",
        "status: open\nverify: contains docs/other.md shipped\n",
        "",
    );
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        has(&f, Severity::Warning, "verify-self-satisfying", "zz-self1"),
        "{f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "verify-self-satisfying", "zz-self2"),
        "legacy grep on the own file too: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "verify-self-satisfying", "zz-self3"),
        "the date-first director marker is the sanctioned idiom: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "verify-self-satisfying", "zz-self4"),
        "another file is not self-satisfying: {f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "verify-self-satisfying", "heuristic"),
        "the finding names itself a heuristic: {f:?}"
    );
}

/// A date-first pattern is one whose line opens with a year, and a year
/// is four digits however the pattern spells them: `2026`, `20[0-9]{2}`,
/// `\d{4}`. A literal year stops matching on January 1, so the pattern
/// that outlives the year must read as the same dated line. A class that
/// is not four digits, or no `-` after it, is no date.
#[test]
fn verify_self_satisfying_reads_a_year_written_as_a_class() {
    let (_dir, root) = channel_store();
    let cases = [
        ("zz-yr01", r"/^- 2026-/", false),
        ("zz-yr02", r"/^- 20[0-9]{2}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}Z blocked→open — director answered$/", false),
        ("zz-yr03", r"/^- \d{4}-\d\d-\d\d director published/", false),
        ("zz-yr04", r"/^- [0-9]{4}-/", false),
        ("zz-yr05", r"/^20[0-9][0-9]-[0-9]{2}-[0-9]{2} director ruled/", false),
        ("zz-yr06", r"/^\s*- 20\d\d-/", false),
        ("zz-yr07", r"/^- [0-9]{3}-/", true),
        ("zz-yr08", r"/^- [0-9]{2}:[0-9]{2} shipped/", true),
        ("zz-yr09", r"/^- 20[0-9]{2} shipped/", true),
        ("zz-yr10", r"/^- \d+ shipped/", true),
        ("zz-yr11", r"/^- shipped 2026-/", true),
        ("zz-yr12", r"/^\s*-\s+shipped/", true),
        ("zz-yr13", r"/^- 20[0-9-]+[0-9TZ:]* .*the lab answered/", false),
        ("zz-yr14", r"/^- [0-9-]+ shipped/", true),
        ("zz-yr15", r"/^- 20[0-9-] shipped/", true),
    ];
    for (id, pattern, _) in cases {
        write_task(
            &root,
            id,
            &format!("status: open\nverify: contains docs/meshwork/{id}-t.md {pattern}\n"),
            "",
        );
    }
    let f = lint_store(&load_repo(&root).unwrap());
    for (id, pattern, warned) in cases {
        assert_eq!(
            has(&f, Severity::Warning, "verify-self-satisfying", id),
            warned,
            "{id} `{pattern}`: {f:?}"
        );
    }
}

/// mw-xb9prd6: prose that invokes a director ruling without quoting the
/// director is the authority-laundering shape; a quoted span settles it.
#[test]
fn ruling_without_quote() {
    let (_dir, root) = channel_store();
    write_task(
        &root,
        "zz-rul1",
        "status: open\nverify: \"true\"\n",
        "Director ruling 2026-09-01: ship the fold as is.\n",
    );
    write_task(
        &root,
        "zz-rul2",
        "status: open\nverify: \"true\"\n",
        "Director ruling 2026-09-01: *\"ship the fold as is\"* — so the fold ships.\n",
    );
    write_task(
        &root,
        "zz-rul3",
        "status: open\nverify: \"true\"\n",
        "\n## comments\n- 2026-09-02 [agent] OWNER CALL: parked until the scale ruling.\n",
    );
    write_task(
        &root,
        "zz-rul4",
        "status: done\nverify: \"true\"\n",
        "director ruled this closed.\n\n## log\n- 2026-09-01 open\u{2192}done\n",
    );
    let f = lint_store(&load_repo(&root).unwrap());
    assert!(
        has(&f, Severity::Warning, "ruling-without-quote", "zz-rul1"),
        "{f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "ruling-without-quote", "zz-rul2"),
        "a quoted span is the director's words: {f:?}"
    );
    assert!(
        has(&f, Severity::Warning, "ruling-without-quote", "zz-rul3"),
        "comments count, and the word stores were written with still reads: {f:?}"
    );
    assert!(
        !has(&f, Severity::Warning, "ruling-without-quote", "zz-rul4"),
        "terminal tasks are history: {f:?}"
    );
}

/// mw-073zekp: a prerequisite placed later than live work that needs it
/// is a contradiction the graph can see — the finding sits on the
/// prerequisite and names the best-placed dependent with both places,
/// transitively; an unranked prerequisite says so; a prerequisite ahead
/// of its dependent, or one whose dependents are all terminal, is silent.
#[test]
fn needs_behind() {
    let (_dir, root) = channel_store();
    let task = |seq: Option<u32>, status: &str, needs: &str| {
        let seq = seq.map(|s| format!("seq: {s}\n")).unwrap_or_default();
        let needs = if needs.is_empty() {
            String::new()
        } else {
            format!("needs: [{needs}]\n")
        };
        format!("status: {status}\nverify: \"true\"\n{seq}{needs}")
    };
    write_task(&root, "zz-pre1", &task(Some(900), "open", ""), "");
    write_task(&root, "zz-dep1", &task(Some(150), "open", "zz-pre1"), "");
    write_task(&root, "zz-pre2", &task(None, "open", ""), "");
    write_task(&root, "zz-mid2", &task(Some(500), "open", "zz-pre2"), "");
    write_task(&root, "zz-dep2", &task(Some(10), "doing", "zz-mid2"), "");
    write_task(&root, "zz-pre3", &task(Some(30), "open", ""), "");
    write_task(&root, "zz-dep3", &task(Some(40), "open", "zz-pre3"), "");
    write_task(&root, "zz-pre4", &task(Some(800), "open", ""), "");
    write_task(
        &root,
        "zz-dep4",
        &task(Some(1), "done", "zz-pre4"),
        "\n## log\n- 2026-08-01 created\n- 2026-08-02 open\u{2192}done\n",
    );
    let f = lint_store(&load_repo(&root).unwrap());
    let on = |pre: &str| -> Vec<&str> {
        f.iter()
            .filter(|x| x.code == "needs-behind" && x.subject == pre)
            .map(|x| x.message.as_str())
            .collect()
    };
    assert_eq!(on("zz-pre1").len(), 1, "one finding per prerequisite: {f:?}");
    assert!(
        on("zz-pre1")[0].contains("900")
            && on("zz-pre1")[0].contains("zz-dep1")
            && on("zz-pre1")[0].contains("150"),
        "both ids and both places: {f:?}"
    );
    assert!(
        on("zz-pre2")[0].contains("unranked") && on("zz-pre2")[0].contains("zz-dep2"),
        "transitive, and the unset seq says so: {f:?}"
    );
    assert!(
        on("zz-mid2")[0].contains("zz-dep2") && on("zz-mid2")[0].contains("500"),
        "the middle of the chain is behind too: {f:?}"
    );
    assert!(
        on("zz-pre3").is_empty() && on("zz-dep3").is_empty(),
        "a prerequisite ahead of its dependent is in order: {f:?}"
    );
    assert!(
        on("zz-pre4").is_empty(),
        "a terminal dependent no longer waits: {f:?}"
    );
    assert!(
        on("zz-dep1").is_empty() && on("zz-dep2").is_empty(),
        "the finding sits on the prerequisite, never the dependent: {f:?}"
    );
}
