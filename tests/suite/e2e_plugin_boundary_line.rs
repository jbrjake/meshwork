// e2e part-file: where the session-boundary hook's line comes from. The
// store's config names it (`[session] handoff_above_tokens`), the binary is
// the one reader of that key, and the hook asks the project's shim for the
// number (`ready --json` carries it): it never opens the config. A store that names no line gets the
// plugin's; a store whose shim gives no answer is said, never guessed at in
// silence. include!d from e2e.rs so test paths stay flat
// (`e2e::plugin_hook_session_boundary_reads_the_stores_line`); the helpers
// are e2e_plugin_boundary.rs's, e2e_plugin_checklist.rs's and
// e2e_session_line.rs's.

/// The alpha store with `top` in its config and the shim an adopter has: a
/// script over the test binary. Committed, so the tree is clean.
fn boundary_line_project(top: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, project) = session_line_store(top);
    checklist_working_shim(&project);
    boundary_commit(&project, "the store as the session found it");
    (dir, project)
}

/// The first line of what the hook says after a close at `context` tokens:
/// the sentence, ahead of any landing checklist. `line` is the line the
/// store is expected to draw, which places the transcript's decoys.
fn boundary_line_says(dir: &Path, project: &Path, context: u64, line: u64) -> Option<String> {
    let transcript = boundary_transcript_for(dir, context, line);
    let input = boundary_input("PostToolUse", "docs/meshwork/meshwork close az-k7f3", &transcript);
    let said = boundary_says(project, "close", &input.to_string())?;
    let text = said["hookSpecificOutput"]["additionalContext"].as_str().expect("a close is never refused");
    Some(text.lines().next().unwrap().to_string())
}

/// How a case gives its store a shim, or leaves it none.
type BoundaryShim = dyn Fn(&Path);

/// What the hook says of a store whose line it could not read.
const BOUNDARY_UNREAD: &str = "`docs/meshwork/meshwork ready --json` named none (no shim, a binary \
     older than the plugin, or a config it refuses)";

/// A store draws its own line, however its config spells the key. The hook
/// is silent at it and under it, speaks one token past it, and names it in
/// the sentence, at `close` and at `start` alike. The line can sit under
/// the plugin's or over it, and a line past every context is never reached.
#[test]
fn plugin_hook_session_boundary_reads_the_stores_line() {
    for (config, line) in [
        ("[session]\nhandoff_above_tokens = 400000\n", 400_000),
        ("[session]\nhandoff_above_tokens = 850_000 # tokens\n", 850_000),
        ("session.handoff_above_tokens = 400000\n", 400_000),
        ("session = { handoff_above_tokens = 0x61A80 }\n", 400_000),
        ("[\"session\"]\r\n'handoff_above_tokens'\t= +400_000\r\n", 400_000),
    ] {
        let (dir, project) = boundary_line_project(config);
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, line);
        let line_k = line / 1000;
        assert_eq!(says(line - 10_000), None, "{config:?}: under the store's line, silence");
        assert_eq!(says(line), None, "{config:?}: at the store's line, silence");
        assert_eq!(
            says(line + 1),
            Some(boundary_sentence_above(line_k, line_k)),
            "{config:?}: one token past the store's line"
        );
        assert_eq!(
            says(line + 12_400),
            Some(boundary_sentence_above(line_k + 12, line_k)),
            "{config:?}: past the store's line"
        );

        let past = boundary_transcript_for(dir.path(), line + 12_400, line);
        let start = boundary_input("PreToolUse", "docs/meshwork/meshwork start az-k7f3", &past);
        let refused = boundary_says(&project, "start", &start.to_string()).expect("a start past the line");
        let reason = refused["hookSpecificOutput"]["permissionDecisionReason"].as_str().unwrap_or_default();
        let expected = format!(
            "{} To start az-k7f3 anyway, say why and run the same start again.",
            boundary_sentence_above(line_k + 12, line_k)
        );
        assert!(
            refused["hookSpecificOutput"]["permissionDecision"] == "deny"
                && reason.lines().next() == Some(expected.as_str()),
            "{config:?}: a start past the store's line is refused with the store's number: {refused}"
        );
    }

    let (dir, project) = boundary_line_project("[session]\nhandoff_above_tokens = 9_000_000_000_000_000_000\n");
    assert_eq!(
        boundary_line_says(dir.path(), &project, 899_000, BOUNDARY_LINE),
        None,
        "a line past every context: where the plugin's would speak, nothing"
    );

    // A store that names no line draws the plugin's.
    for config in ["", "[session]\n", "[stats]\nwindow_days = 7\n"] {
        let (dir, project) = boundary_line_project(config);
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, BOUNDARY_LINE);
        assert_eq!(says(410_000), None, "{config:?}: under the plugin's line, silence");
        assert_eq!(says(760_400), Some(boundary_sentence(760)), "{config:?}: past the plugin's line");
    }
}

/// The hook has the store's line from the store's binary or it has not got
/// it, and then it says so: the sentence past the plugin's line carries the
/// reason, and a close under the plugin's line, where a line of the store's
/// own may already be behind the session, gets the reason alone. A start is
/// refused only past a line the hook knows. The stores here: one with no
/// shim, one whose config the binary refuses, one whose binary predates the
/// key, and one whose shim prints something else.
#[test]
fn plugin_hook_session_boundary_says_a_line_it_cannot_read() {
    let refused_config = "[session]\nhandoff_above_tokens = 0\n";
    let no_shim = |_: &Path| {};
    let older_binary = |project: &Path| {
        checklist_shim(
            project,
            "#!/bin/sh\necho '{\"meshwork\":{\"version\":\"0.5.3\",\"schema\":2},\"verb\":\"ready\",\
             \"data\":{\"addressed\":[],\"asks_out\":[],\"rows\":[],\"scope\":null,\"total\":0}}'\n",
        );
    };
    let other_words = |project: &Path| {
        checklist_shim(project, "#!/bin/sh\necho 'handoff_above_tokens = 400000'\necho '\"handoff_above_tokens\":400000'\n");
    };
    let cases: [(&str, &str, &BoundaryShim); 5] = [
        ("no shim", "", &no_shim),
        ("no shim, and a line in the config", "[session]\nhandoff_above_tokens = 400000\n", &no_shim),
        ("a config the binary refuses", refused_config, &checklist_working_shim),
        ("a binary older than the key", "[session]\nhandoff_above_tokens = 400000\n", &older_binary),
        ("a shim that prints something else", "", &other_words),
    ];
    for (name, config, shim) in cases {
        let (dir, project) = session_line_store(config);
        shim(&project);
        boundary_commit(&project, "the store as the session found it");
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, BOUNDARY_LINE);

        assert_eq!(
            says(410_000),
            Some(format!(
                "meshwork: context is 410K tokens, and this store's handoff line could not be read: \
                 {BOUNDARY_UNREAD}. The plugin's 750K stands until it can be."
            )),
            "{name}: a close under the plugin's line"
        );
        let past = format!(
            "{} The store's own line could not be read: {BOUNDARY_UNREAD}; 750K is the plugin's.",
            boundary_sentence(760)
        );
        assert_eq!(says(760_400), Some(past.clone()), "{name}: a close past the plugin's line");

        let start = |context: u64| {
            let transcript = boundary_transcript(dir.path(), context);
            let input = boundary_input("PreToolUse", "docs/meshwork/meshwork start az-k7f3", &transcript);
            boundary_says(&project, "start", &input.to_string())
        };
        assert_eq!(start(410_000), None, "{name}: a start under the plugin's line goes ahead unremarked");
        let refused = start(760_400).unwrap_or_else(|| panic!("{name}: a start past the plugin's line"));
        let expected = format!("{past} To start az-k7f3 anyway, say why and run the same start again.");
        assert_eq!(
            refused["hookSpecificOutput"]["permissionDecisionReason"].as_str().and_then(|r| r.lines().next()),
            Some(expected.as_str()),
            "{name}: {refused}"
        );
    }
}

/// A config that holds a handoff line where nothing reads it (the key or
/// its table misspelled, the header left out) is not a store that names no
/// line: the binary tells the queue so, and the hook says it the way it
/// says a line it could not read. A line in force governs whatever else the
/// config holds.
#[test]
fn plugin_hook_session_boundary_says_a_line_in_force_nowhere() {
    let misplaced = "its config holds a handoff line where nothing reads it, and \
                     `docs/meshwork/meshwork lint` names it";
    for config in [
        "[sesion]\nhandoff_above_tokens = 400000\n",
        "[session]\nhandoff_above_token = 400000\n",
        "handoff_above_tokens = 400000\n",
    ] {
        let (dir, project) = boundary_line_project(config);
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, BOUNDARY_LINE);
        assert_eq!(
            says(410_000),
            Some(format!(
                "meshwork: context is 410K tokens, and this store's handoff line could not be read: \
                 {misplaced}. The plugin's 750K stands until it can be."
            )),
            "{config:?}: a close under the plugin's line"
        );
        assert_eq!(
            says(760_400),
            Some(format!(
                "{} The store's own line could not be read: {misplaced}; 750K is the plugin's.",
                boundary_sentence(760)
            )),
            "{config:?}: a close past the plugin's line"
        );
    }

    let both = "[session]\nhandoff_above_tokens = 400000\nline = 2\n\n[sesion]\nhandoff_above_tokens = 300000\n";
    let (dir, project) = boundary_line_project(both);
    let says = |context: u64| boundary_line_says(dir.path(), &project, context, 400_000);
    assert_eq!(says(390_000), None, "the line in force governs: under it, silence");
    assert_eq!(says(412_400), Some(boundary_sentence_above(412, 400)), "and past it, its own sentence");
}

/// The hook never opens the store's config: the binary is the one reader of
/// the key, so no spelling can mean one thing to it and another to the
/// hook. It asks through the queue, which is a read; `prime` moves the
/// upstream bookmark, and a hook that ran it would spend a session's look.
#[test]
fn plugin_hook_session_boundary_leaves_the_config_to_the_binary() {
    let script = std::fs::read_to_string(plugin_root().join("hooks/session-boundary.sh")).unwrap();
    assert!(!script.contains("config.toml"), "the hook names the store's config");
    assert!(script.contains("ready --json"), "the hook asks the shim's queue for the line");
    assert!(!script.contains("prime"), "the hook runs or names prime");
}
