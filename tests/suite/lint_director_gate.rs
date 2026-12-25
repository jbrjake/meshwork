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

/// A store writes its holds where it writes everything else: in the body.
/// The eleven a store held and the lint missed are the first cases, each in
/// its own words. A body also cites the director far more often than it
/// waits on them, so a sentence that records when they spoke, holds the
/// phrase inside a quotation, or names a condition that has not happened is
/// no hold, and neither is a phrase that runs on into another word or a
/// number.
#[test]
fn lint_director_gate_reads_the_body() {
    let (_dir, root) = channel_store();
    let held = [
        ("zz-b01", "Owner decision needed: relocate the links, or accept the warnings.", "owner decision needed"),
        ("zz-b02", "OWNER QUESTION: adopt the portfolio rule, or keep the gate-only build.", "owner question:"),
        ("zz-b03", "Items 1 and 4 need no ruling; item 2 needs the owner before anything is built.", "needs the owner before"),
        ("zz-b04", "That is a semantic choice the owner has not ruled — read it back before building.", "owner has not ruled"),
        ("zz-b05", "Read-back owed before the first line: this changes what a row reports.", "read-back owed"),
        ("zz-b06", "Not changed in the session that found it: narrowing a gate is the owner's call.", "owner's call"),
        ("zz-b07", "They also shipped \"refused by name\"; whether they get tasks of their own is a\nquestion for the owner, not decided here.", "question for the owner"),
        ("zz-b08", "Not decided, ask the owner before assuming: whether nesting routes to the tower;\nRESEARCH §0.1 \"Not said\".", "ask the owner"),
        ("zz-b09", "The spelling is an agent choice for read-back; the owner ruled the semantics only.", "for read-back"),
        ("zz-b10", "Everything below is agent-derived and unratified — read back (heard / will build /\nwill NOT build) before any code.", "read back (heard / will build / will not build) before any code"),
        ("zz-b11", "To read back to the director before any code, because the extent is not one number.", "read back to the director before any code"),
        ("zz-b12", "Each bring-up needs the owner's word and the wall-clock said first.", "needs the owner's word"),
    ];
    for (id, body, _) in held {
        write_task(&root, id, "status: open\nverify: \"true\"\n", &format!("\n{body}\n"));
    }
    // The other two of the eleven: read-back words in a handoff, and a
    // verify whose sign-off alternates the act.
    write_task(
        &root,
        "zz-b13",
        "status: open\nverify: \"true\"\nhandoff: |\n  Owner read-back\n  still pending, put it first.\n",
        "",
    );
    write_task(
        &root,
        "zz-b14",
        "status: open\nverify: contains docs/meshwork/zz-t.md /^2026-[0-9][0-9]-[0-9][0-9] owner (approved|ruled)/\n",
        "",
    );
    let quiet = [
        ("zz-q01", "RATIFIED: 2026-11-18, in-conversation — the scope is the owner's call."),
        ("zz-q02", "Re-running those tables is the owner's call — the owner, 2026-09-08: \"we don't need more speed\"."),
        ("zz-q03", "The owner, in-conversation, verbatim: \"hold the release until the owner says so\"."),
        ("zz-q04", "Not in scope now, by the owner's word."),
        ("zz-q05", "The owner's words were about the publish rows."),
        ("zz-q06", "Rehearsed under the construction key until the owner's Secure Enclave key exists."),
        ("zz-q07", "If the box stays unreachable, ask the owner whether it moved."),
        ("zz-q08", "This is the owner's call 7 (*\"7: yes.\"*, on the umbrella)."),
        ("zz-q09", "A step frame's retractions are read back before the push."),
        ("zz-q10", "The lint found none of the eleven owner questions the store held in prose."),
        ("zz-q11", "The owner asked for this. Start in src/doors.rs."),
        ("zz-q14", "The ruling reads \"that stays the owner's call\" and nothing here changes it."),
        ("zz-q15", "The owner, in session: \"we defer mail for now. So all notification. Nothing is\nbuilt until the owner says so.\""),
        ("zz-q16", "Lint reads `stays the owner's word` as a hold anywhere."),
    ];
    for (id, body) in quiet {
        write_task(&root, id, "status: open\nverify: \"true\"\n", &format!("\n{body}\n"));
    }
    // A body's hold that is already a held question, and one on a task
    // that is over.
    write_task(
        &root,
        "zz-q12",
        "status: blocked\nblocked-reason: a question for the director\ndirector-question: Which rule?\nverify: \"true\"\n",
        "\nOwner decision needed: which rule.\n",
    );
    write_task(
        &root,
        "zz-q13",
        "status: done\nverify: \"true\"\n",
        "\nOwner decision needed: which rule.\n\n## log\n- 2026-09-01 created\n- 2026-09-02 open\u{2192}done\n",
    );

    let f = lint_store(&load_repo(&root).unwrap());
    let code = "director-gate-in-prose";
    let said = |id: &str| {
        f.iter()
            .find(|x| x.code == code && x.subject == id)
            .map(|x| x.message.clone())
            .unwrap_or_default()
    };
    for (id, body, phrase) in held {
        assert!(
            said(id).contains(&format!("body says `{phrase}`")),
            "{id} `{body}`: {:?}",
            said(id)
        );
    }
    assert!(said("zz-b13").contains("handoff says `read-back still pending`"), "{:?}", said("zz-b13"));
    assert!(said("zz-b14").contains("verify waits on `owner (approved`"), "{:?}", said("zz-b14"));
    for (id, body) in quiet {
        assert!(!has(&f, Severity::Warning, code, id), "{id} `{body}`: {:?}", said(id));
    }
    for id in ["zz-q12", "zz-q13"] {
        assert!(!has(&f, Severity::Warning, code, id), "{id}: {:?}", said(id));
    }
}

/// `director-question:` holds a question only on a blocked task. On a live
/// task that is not blocked the queue offers the work and `prime` asks
/// nothing: a hand edit or a merge leaves that state, and it is not prose
/// for `director-gate-in-prose` to read. `question-unheld` names it, with
/// the call that holds the question.
#[test]
fn lint_question_unheld() {
    let (_dir, root) = channel_store();
    let asked = "verify: \"true\"\ndirector-question: Which rig runs it?\n";
    write_task(&root, "zz-unh1", &format!("status: open\n{asked}"), "");
    write_task(
        &root,
        "zz-unh2",
        &format!("status: doing\nclaimed-by: s1\n{asked}"),
        "\n## log\n- 2026-09-01 created\n- 2026-09-02 open\u{2192}doing \u{2014} claimed by s1\n",
    );
    // Held: the state the key is for.
    write_task(
        &root,
        "zz-unh3",
        &format!("status: blocked\nblocked-reason: a question for the director\n{asked}"),
        "",
    );
    // History: a terminal task has no work to hold.
    write_task(
        &root,
        "zz-unh4",
        &format!("status: dropped\n{asked}"),
        "\n## log\n- 2026-09-01 created\n- 2026-09-02 open\u{2192}dropped\n",
    );

    let f = lint_store(&load_repo(&root).unwrap());
    let code = "question-unheld";
    for (id, status) in [("zz-unh1", "open"), ("zz-unh2", "doing")] {
        assert!(
            has(&f, Severity::Warning, code, &format!("{id} `director-question:` on a task that is {status}")),
            "{id}: {f:?}"
        );
        assert!(
            has(&f, Severity::Warning, code, &format!("block {id} --director \"<question>\"")),
            "the finding names the call that holds it: {f:?}"
        );
    }
    for (id, why) in [("zz-unh3", "a blocked task holds its question"), ("zz-unh4", "terminal tasks are history")] {
        assert!(!has(&f, Severity::Warning, code, id), "{why}: {f:?}");
    }
    assert!(
        !f.iter().any(|x| x.code == "director-gate-in-prose"),
        "one finding for one state: {f:?}"
    );
}
