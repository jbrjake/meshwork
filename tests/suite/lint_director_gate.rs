// A decision that waits on the director and is written only into prose — a
// block reason, a handoff, a verify that waits for a sign-off line — is a
// gate nobody is asked about. `director-gate-in-prose` names it on a live task
// that holds no question for the director and has no answered one behind it.
// Part-file of `lint.rs` (include!), so the paths stay `lint::<name>`.

#[test]
fn lint_director_gate_in_prose() {
    let (_dir, root) = channel_store();
    let sign_off = "verify: contains docs/meshwork/zz-t.md /2026-[0-9-]+ director ruled/\n";
    // The three places a hold gets parked.
    write_task(
        &root,
        "zz-gat1",
        "status: blocked\nblocked-reason: \"director's call: which rig runs it\"\nverify: \"true\"\n",
        "",
    );
    write_task(
        &root,
        "zz-gat2",
        "status: open\nverify: \"true\"\nhandoff: |\n  The swap waits on the\n  director\u{2019}s word.\n",
        "",
    );
    write_task(&root, "zz-gat3", &format!("status: open\n{sign_off}"), "");
    // Held as a question: the record the finding asks for.
    write_task(
        &root,
        "zz-gat4",
        &format!(
            "status: blocked\nblocked-reason: \"the director's call\"\n\
             director-question: Which rig runs it?\n{sign_off}"
        ),
        "",
    );
    // Asked and answered: the log holds the record.
    write_task(
        &root,
        "zz-gat5",
        &format!("status: open\n{sign_off}"),
        "\n## log\n- 2026-09-01 created\n\
         - 2026-09-02 open\u{2192}blocked \u{2014} a question for the director: Which rig?\n\
         - 2026-09-03 blocked\u{2192}open \u{2014} director answered\n",
    );
    // History, and a director who is only mentioned.
    write_task(
        &root,
        "zz-gat6",
        "status: dropped\nblocked-reason: \"director's call\"\nverify: \"true\"\n",
        "\n## log\n- 2026-09-01 created\n- 2026-09-02 blocked\u{2192}dropped\n",
    );
    write_task(
        &root,
        "zz-gat7",
        "status: open\nverify: \"true\"\nhandoff: |\n  The director asked for this on 2026-09-01. Start in src/doors.rs.\n",
        "",
    );

    let f = lint_store(&load_repo(&root).unwrap());
    let code = "director-gate-in-prose";
    let said = |id: &str| {
        f.iter()
            .find(|x| x.code == code && x.subject == id)
            .map(|x| x.message.clone())
            .unwrap_or_default()
    };
    assert!(said("zz-gat1").contains("blocked-reason says `director's call`"), "{f:?}");
    assert!(
        said("zz-gat2").contains("handoff says `director's word`"),
        "a wrapped line and a curly apostrophe still read: {f:?}"
    );
    assert!(said("zz-gat3").contains("verify waits on `director ruled`"), "{f:?}");
    for id in ["zz-gat1", "zz-gat2", "zz-gat3"] {
        assert!(has(&f, Severity::Warning, code, id), "{id}: {f:?}");
        assert!(
            said(id).contains(&format!("block {id} --director \"<question>\"")),
            "the finding names the way out: {f:?}"
        );
    }
    for (id, why) in [
        ("zz-gat4", "a held question is the record"),
        ("zz-gat5", "an answered question is the record"),
        ("zz-gat6", "terminal tasks are history"),
        ("zz-gat7", "naming the director is not a gate"),
    ] {
        assert!(!has(&f, Severity::Warning, code, id), "{why}: {f:?}");
    }
}

/// Sessions write `owner` for the director, and stores hold years of it:
/// every phrase reads in that word as it does in `director`, and the
/// finding quotes the word the text used.
#[test]
fn lint_director_gate_reads_the_other_word() {
    let (_dir, root) = channel_store();
    write_task(
        &root,
        "zz-own1",
        "status: blocked\nblocked-reason: \"owner's call: which rig runs it\"\nverify: \"true\"\n",
        "",
    );
    write_task(
        &root,
        "zz-own2",
        "status: open\nverify: contains docs/meshwork/zz-t.md /2026-[0-9-]+ owner ruled/\n",
        "",
    );
    write_task(
        &root,
        "zz-own3",
        "status: open\nverify: \"true\"\nhandoff: |\n  Parked: waiting on the owner.\n",
        "",
    );

    let f = lint_store(&load_repo(&root).unwrap());
    let code = "director-gate-in-prose";
    let said = |id: &str| {
        f.iter()
            .find(|x| x.code == code && x.subject == id)
            .map(|x| x.message.clone())
            .unwrap_or_default()
    };
    assert!(said("zz-own1").contains("blocked-reason says `owner's call`"), "{f:?}");
    assert!(said("zz-own2").contains("verify waits on `owner ruled`"), "{f:?}");
    assert!(said("zz-own3").contains("handoff says `waiting on the owner`"), "{f:?}");
    for id in ["zz-own1", "zz-own2", "zz-own3"] {
        assert!(
            said(id).contains(&format!("block {id} --director \"<question>\"")),
            "the way out is named in the binary's word: {f:?}"
        );
    }
}
