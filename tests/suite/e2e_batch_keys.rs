// `add --batch` key spellings: the flag's name for a slot is read as the
// schema key, and one refusal names every key the schema does not know.

const FLAG_SPELLED_BATCH: &str = "\
---
title: Fix the door check
cat: engine/doors
doc: docs/SPEC.md#doors
label: ask
verify: exists docs/SPEC.md
---
";

/// `cat:`, `doc:` and `label:` — the names `--cat`, `--docs` and `--label`
/// teach — land as `category:`, `docs:` and `labels:`, on disk and in the
/// dry-run alike. Two unknown keys in two tasks are both named by a single
/// refusal that writes nothing.
#[test]
fn batch_accepts_flag_spellings_and_reports_every_bad_key() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    std::fs::write(repo.join("docs/SPEC.md"), "# Spec\n\n## Doors\n").unwrap();

    let schema_keys = [
        "\ncategory: engine/doors\n",
        "\ndocs:\n  - docs/SPEC.md#doors\n",
        "\nlabels: [ask]\n",
    ];
    let flag_keys = ["\ncat:", "\ndoc:", "\nlabel:"];

    let dry = stdout_of(
        &meshwork(&repo)
            .args(["add", "--batch", "-", "--dry-run"])
            .write_stdin(FLAG_SPELLED_BATCH)
            .assert()
            .success(),
    );
    for key in schema_keys {
        assert!(dry.contains(key), "dry-run lacks {key:?}:\n{dry}");
    }
    for key in flag_keys {
        assert!(!dry.contains(key), "dry-run kept {key:?}:\n{dry}");
    }

    let out = stdout_of(
        &meshwork(&repo)
            .args(["add", "--batch", "-"])
            .write_stdin(FLAG_SPELLED_BATCH)
            .assert()
            .success(),
    );
    let id = out.lines().next().unwrap();
    let file = std::fs::read_to_string(task_file(&repo, id)).unwrap();
    for key in schema_keys {
        assert!(file.contains(key), "file lacks {key:?}:\n{file}");
    }
    for key in flag_keys {
        assert!(!file.contains(key), "file kept {key:?}:\n{file}");
    }
    // The store reads them back as the fields they are.
    let rows = stdout_of(
        &meshwork(&repo)
            .args([
                "q",
                "SELECT t.category, l.label FROM tasks t JOIN labels l ON l.gid = t.gid",
            ])
            .assert()
            .success(),
    );
    assert!(rows.contains("engine/doors") && rows.contains("ask"), "{rows}");
    let lint = meshwork(&repo).arg("lint").assert();
    let lint = format!("{}{}", stdout_of(&lint), stderr_of(&lint));
    assert!(!lint.contains("unknown frontmatter key"), "{lint}");

    // Two unknown keys, two tasks, one refusal: each named with its task's
    // position — and handle, when it has one — and the schema key a slip
    // away from it; the keys a batch takes close the message.
    let before = crate::common::file_inventory(&repo);
    let refused = meshwork(&repo)
        .args(["add", "--batch", "-"])
        .write_stdin(
            "---\nhandle: door\ntitle: One\nsevrity: high\nverify: \"true\"\n---\n\
             ---\ntitle: Two\nverify: \"true\"\n---\n\
             ---\ntitle: Three\ncatgory: a/b\nverify: \"true\"\n---\n",
        )
        .assert()
        .failure();
    let err = stderr_of(&refused);
    assert!(err.contains("batch task 1 (@door): `sevrity`\n"), "{err}");
    assert!(
        err.contains("batch task 3: `catgory` — the schema key is `category`\n"),
        "{err}"
    );
    assert!(err.contains("2 unknown frontmatter keys"), "{err}");
    assert!(err.contains("nothing written"), "{err}");
    assert!(err.contains("a batch takes: handle, title,"), "{err}");
    assert_eq!(before, crate::common::file_inventory(&repo), "nothing written");
}

/// One key per task, whatever it is called: the flag spelling beside the
/// schema key is refused naming both, and a key written twice is refused
/// with the list form — neither falls through to the parser's merge-damage
/// advice, which is about files on disk.
#[test]
fn batch_refuses_two_lines_for_one_key() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    let before = crate::common::file_inventory(&repo);
    let refuse = |doc: &str| {
        stderr_of(
            &meshwork(&repo)
                .args(["add", "--batch", "-"])
                .write_stdin(doc.to_string())
                .assert()
                .failure(),
        )
    };

    let err = refuse("---\ntitle: Both\ncat: a/b\ncategory: a/c\n---\n");
    assert!(
        err.contains("batch task 1: `cat:` and `category:` are one key"),
        "{err}"
    );

    let err = refuse("---\ntitle: Twice\ndoc: docs/a.md\ndoc: docs/b.md\n---\n");
    assert!(err.contains("batch task 1: `doc:` is given twice"), "{err}");
    assert!(err.contains("docs: [a, b]"), "{err}");
    assert!(!err.contains("lint --fix"), "{err}");

    let err = refuse("---\ntitle: One\n---\n---\ntitle: Two\ntitle: Three\n---\n");
    assert!(err.contains("batch task 2: `title:` is given twice"), "{err}");

    assert_eq!(before, crate::common::file_inventory(&repo), "nothing written");
}

/// A top-level line with no colon is refused as what it is; it never
/// reaches the slicing that assumes `key:`.
#[test]
fn batch_refuses_a_line_that_is_not_key_value() {
    let (_g, repo) = git_repo("work");
    init_store(&repo);
    for bare in ["docs", "status", "from", "urgent"] {
        let out = meshwork(&repo)
            .args(["add", "--batch", "-", "--dry-run"])
            .write_stdin(format!("---\ntitle: Bare\n{bare}\n---\n"))
            .assert()
            .failure()
            .code(1);
        let err = stderr_of(&out);
        assert!(
            err.contains(&format!("batch task 1: `{bare}` is not a `key: value` line")),
            "{err}"
        );
    }
}
