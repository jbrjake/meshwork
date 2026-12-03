// e2e part-file: the store's session line, `[session] handoff_above_tokens`
// in config.toml, as the binary reads it. Every spelling TOML allows is the
// same setting; a value that is no count of tokens stops the store loading;
// a key under `[session]` nothing reads is a lint warning; and
// `ready --json` is where the plugin's boundary hook gets the number: the
// queue is a read, and `prime` is not (its upstream look moves a bookmark).
// include!d from e2e.rs so test paths stay flat
// (`e2e::session_line_reaches_the_queue_in_every_toml_spelling`).

/// The alpha store with `top` among its config's top-level keys, ahead of
/// the first table header, so a bare dotted key is the root table's.
fn session_line_store(top: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, repo) = fixture_repo("alpha");
    let config = repo.join("docs/meshwork/config.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    let (keys, tables) = text.split_once("\n[hierarchy]").expect("alpha's config has a [hierarchy] table");
    std::fs::write(&config, format!("{keys}\n{top}\n[hierarchy]{tables}")).unwrap();
    (dir, repo)
}

/// The line `ready --json` reports for the store.
fn session_line_in_ready(repo: &Path) -> serde_json::Value {
    let out = meshwork(repo).args(["ready", "--json"]).assert().success();
    let json: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    json["data"]["session"]["handoff_above_tokens"].clone()
}

/// Whether `ready --json` says the config holds a handoff line that is in
/// force nowhere.
fn session_line_misplaced(repo: &Path) -> serde_json::Value {
    let out = meshwork(repo).args(["ready", "--json"]).assert().success();
    let json: serde_json::Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    json["data"]["session"]["handoff_line_misplaced"].clone()
}

/// The key is TOML, and every way TOML has of writing it is the one
/// setting: a table header, a dotted key, an inline table, quoted names,
/// underscores, a sign, another base, a comment, either line ending. A store
/// that names no line reports none.
#[test]
fn session_line_reaches_the_queue_in_every_toml_spelling() {
    for spelling in [
        "[session]\nhandoff_above_tokens = 400000\n",
        "[session] # where a session hands off\n  handoff_above_tokens=400_000 # tokens\n",
        "session.handoff_above_tokens = 400000\n",
        "session . handoff_above_tokens = +400_000\n",
        "session = { handoff_above_tokens = 400000 }\n",
        "[session]\n\"handoff_above_tokens\" = 400000\n",
        "[\"session\"]\n'handoff_above_tokens' = 0x61A80\n",
        "\"session\".\"handoff\\u005Fabove_tokens\" = 0o1415200\n",
        "[ session ]\r\nhandoff_above_tokens\t=\t400000\r\n",
        "[session]\n# handoff_above_tokens = 300000\nhandoff_above_tokens = 400000\n",
    ] {
        let (_dir, repo) = session_line_store(spelling);
        assert_eq!(session_line_in_ready(&repo), serde_json::json!(400_000), "{spelling:?}");
    }
    for none in ["", "[session]\n", "[session]\n# handoff_above_tokens = 400000\n", "[stats]\nwindow_days = 7\n"] {
        let (_dir, repo) = session_line_store(none);
        assert_eq!(session_line_in_ready(&repo), serde_json::Value::Null, "{none:?} names no line");
    }
}

/// A line that is not a whole number of tokens, 1 or more, is no setting,
/// and the store says so instead of running without it: it does not load,
/// so the digest a session starts from, the queue, lint, a query and a
/// claim each stop on the key and the value found. A config the parser
/// stops on (text that is not TOML, a number past 64 bits, a `session` that
/// is no table) stops them too.
#[test]
fn session_line_is_refused_when_it_is_no_count() {
    for (spelling, found) in [
        ("[session]\nhandoff_above_tokens = 0\n", "0"),
        ("[session]\nhandoff_above_tokens = -400000\n", "-400000"),
        ("[session]\nhandoff_above_tokens = \"400000\"\n", "\"400000\""),
        ("[session]\nhandoff_above_tokens = \"400k\"\n", "\"400k\""),
        ("[session]\nhandoff_above_tokens = 400000.5\n", "400000.5"),
        ("[session]\nhandoff_above_tokens = 4e5\n", "400000.0"),
        ("[session]\nhandoff_above_tokens = true\n", "true"),
        ("session.handoff_above_tokens = [400000]\n", "[400000]"),
        ("session = { handoff_above_tokens = { tokens = 400000 } }\n", "{ tokens = 400000 }"),
    ] {
        let (_dir, repo) = session_line_store(spelling);
        for verb in [
            &["prime"][..],
            &["ready"],
            &["ready", "--json"],
            &["lint"],
            &["q", "SELECT id FROM tasks"],
            &["start", "az-n33d"],
        ] {
            let out = meshwork(&repo).args(verb).assert().failure();
            let err = stderr_of(&out);
            assert!(
                err.contains("config.toml")
                    && err.contains(&format!("`[session] handoff_above_tokens` is {found}"))
                    && err.contains("a whole number of tokens, 1 or more"),
                "{spelling:?}, `{}`: {err}",
                verb.join(" ")
            );
            assert_eq!(stdout_of(&out), "", "{spelling:?}, `{}`: nothing but the refusal", verb.join(" "));
        }
    }
    for unparsed in [
        "[session]\nhandoff_above_tokens = 400K\n",
        "[session]\nhandoff_above_tokens = 0400000\n",
        "[session]\nhandoff_above_tokens = 99999999999999999999\n",
        "[session]\nhandoff_above_tokens =\n",
        "session = 400000\n",
    ] {
        let (_dir, repo) = session_line_store(unparsed);
        let out = meshwork(&repo).args(["ready", "--json"]).assert().failure();
        let err = stderr_of(&out);
        assert!(err.contains("config.toml"), "{unparsed:?}: {err}");
        assert_eq!(stdout_of(&out), "", "{unparsed:?}: nothing but the refusal");
    }
}

/// A line that is written and in force nowhere is an error lint reports,
/// since no reader fails on a key it does not know: a key under `[session]`
/// that nothing reads (most likely the one that is read, misspelled), and
/// the key itself under another table or under none (the table misspelled,
/// or left out). The store loads without the line and lint fails, naming
/// what it found and where the line belongs. A config that has the key
/// where it belongs, or no line at all, draws no finding.
#[test]
fn session_line_lint_names_a_line_in_force_nowhere() {
    let lint = |repo: &Path| -> (bool, Vec<String>) {
        let out = meshwork(repo).arg("lint").output().unwrap();
        let rows = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .filter(|l| l.contains("config-unknown-key"))
            .map(str::to_string)
            .collect();
        (out.status.success(), rows)
    };
    let cases: [(&str, &[&str], Option<u64>); 9] = [
        ("[session]\nhandoff_above_token = 400000\n", &["`[session]` holds `handoff_above_token`"], None),
        ("session.handoff_tokens = 400000\n", &["`[session]` holds `handoff_tokens`"], None),
        (
            "[session]\nhandoff_above_tokens = 400000\nHandoff_Above_Tokens = 1\nline = 2\n",
            &["`[session]` holds `Handoff_Above_Tokens`", "`[session]` holds `line`"],
            Some(400_000),
        ),
        ("[sesion]\nhandoff_above_tokens = 400000\n", &["`handoff_above_tokens` is under `[sesion]`"], None),
        ("sessions.handoff_above_tokens = 400000\n", &["`handoff_above_tokens` is under `[sessions]`"], None),
        ("[Session]\nhandoff_above_tokens = 400000\n", &["`handoff_above_tokens` is under `[Session]`"], None),
        ("handoff_above_tokens = 400000\n", &["`handoff_above_tokens` is under no table"], None),
        (
            "[stats]\nwindow_days = 7\nhandoff_above_tokens = 400000\n",
            &["`handoff_above_tokens` is under `[stats]`"],
            None,
        ),
        (
            "[session.limits]\nhandoff_above_tokens = 400000\n",
            &["`[session]` holds `limits`", "`handoff_above_tokens` is under `[session.limits]`"],
            None,
        ),
    ];
    for (spelling, named, line) in cases {
        let (_dir, repo) = session_line_store(spelling);
        let (passed, rows) = lint(&repo);
        assert!(!passed, "{spelling:?}: lint fails on a line in force nowhere");
        assert_eq!(rows.len(), named.len(), "{spelling:?}: one finding each: {rows:?}");
        for (row, name) in rows.iter().zip(named) {
            assert!(
                row.starts_with("error[config-unknown-key] config.toml:")
                    && row.contains(name)
                    && row.contains("`[session] handoff_above_tokens`"),
                "{spelling:?}: {row}"
            );
        }
        assert_eq!(session_line_in_ready(&repo), serde_json::json!(line), "{spelling:?}: the store loads");
        // The queue tells the hook when a line was written and none is in
        // force, so the hook is not left to take the store for one that
        // names no line.
        assert_eq!(
            session_line_misplaced(&repo),
            serde_json::json!(line.is_none()),
            "{spelling:?}: a line in force nowhere"
        );
    }

    for clean in ["", "[session]\nhandoff_above_tokens = 400000\n", "[session]\n"] {
        let (_dir, repo) = session_line_store(clean);
        assert_eq!(lint(&repo), (true, Vec::new()), "{clean:?}");
        assert_eq!(session_line_misplaced(&repo), serde_json::json!(false), "{clean:?}");
    }
}
