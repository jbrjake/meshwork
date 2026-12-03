// e2e part-file: where the session-boundary hook's line comes from. A store
// names its own in `config.toml`, `[session] handoff_above_tokens`; a store
// that names none, or names something that is not a whole number of tokens,
// gets the hook's own. include!d from e2e.rs so test paths stay flat
// (`e2e::plugin_hook_session_boundary_reads_the_stores_line`); the helpers
// are e2e_plugin_boundary.rs's.

/// The alpha store with `tail` appended to its config, committed, so the
/// landing checklist has nothing to add to the sentence.
fn boundary_project_with_config(tail: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, project) = fixture_repo("alpha");
    let config = project.join("docs/meshwork/config.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("{text}{tail}")).unwrap();
    boundary_commit(&project, "the store as the session found it");
    (dir, project)
}

/// What the hook adds to the agent's context after a close at `context`
/// tokens, in a store whose line is expected to be `line`.
fn boundary_line_says(dir: &Path, project: &Path, context: u64, line: u64) -> Option<serde_json::Value> {
    let transcript = boundary_transcript_for(dir, context, line);
    let input = boundary_input("PostToolUse", "docs/meshwork/meshwork close az-k7f3", &transcript);
    boundary_says(project, "close", &input.to_string())
        .map(|said| said["hookSpecificOutput"]["additionalContext"].clone())
}

/// A store draws its own line: `[session] handoff_above_tokens`, a whole
/// number of tokens. The hook is silent at it and under it, speaks one token
/// past it, and names it in the sentence, at `close` and at `start` alike.
/// The line can sit under the hook's own or over it.
#[test]
fn plugin_hook_session_boundary_reads_the_stores_line() {
    for (config, line) in [
        ("\n[session]\nhandoff_above_tokens = 400000\n", 400_000),
        ("\n[session]\nhandoff_above_tokens = 850000\n", 850_000),
        // The ways a hand writes the same thing.
        ("\n[session] # where a session hands off\n  handoff_above_tokens=400_000 # tokens\n", 400_000),
        ("\n[ session ]\r\nhandoff_above_tokens\t=\t400000\r\n", 400_000),
        ("\n[session]\n# handoff_above_tokens = 300000\nother = 1\nhandoff_above_tokens = 400000\n", 400_000),
        ("\n[session]\nhandoff_above_tokens = 400000\n\n[stats]\nwindow_days = 7\n", 400_000),
    ] {
        let (dir, project) = boundary_project_with_config(config);
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, line);
        let line_k = line / 1000;
        assert_eq!(says(line - 10_000), None, "{config:?}: under the store's line, silence");
        assert_eq!(says(line), None, "{config:?}: at the store's line, silence");
        assert_eq!(
            says(line + 1),
            Some(boundary_sentence_above(line_k, line_k).into()),
            "{config:?}: one token past the store's line"
        );
        assert_eq!(
            says(line + 12_400),
            Some(boundary_sentence_above(line_k + 12, line_k).into()),
            "{config:?}: past the store's line"
        );

        let past = boundary_transcript_for(dir.path(), line + 12_400, line);
        let start = boundary_input("PreToolUse", "docs/meshwork/meshwork start az-k7f3", &past);
        assert_eq!(
            boundary_says(&project, "start", &start.to_string()),
            Some(serde_json::json!({"hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": format!(
                    "{} To start az-k7f3 anyway, say why and run the same start again.",
                    boundary_sentence_above(line_k + 12, line_k)
                ),
            }})),
            "{config:?}: a start past the store's line is refused with the store's number"
        );
    }

    // A line no session reaches is the store's all the same: where the
    // hook's own would speak, nothing.
    let (dir, project) = boundary_project_with_config("\n[session]\nhandoff_above_tokens = 99999999999999999999\n");
    assert_eq!(
        boundary_line_says(dir.path(), &project, 899_000, BOUNDARY_LINE),
        None,
        "a line past every context"
    );
}

/// The line is the store's only when `[session]` holds the key and the key
/// holds a whole number of at least one token. Anything else is no line, and
/// the hook draws its own: silent at 410K, where a line of 400K read out of
/// any of these would speak, and speaking past 750K.
#[test]
fn plugin_hook_session_boundary_keeps_its_own_line_otherwise() {
    for config in [
        // The key in another table, or in none.
        "\n[stats]\nhandoff_above_tokens = 400000\n",
        "\n[session]\nother = 1\n\n[stats]\nhandoff_above_tokens = 400000\n",
        "\n[sessions]\nhandoff_above_tokens = 400000\n",
        "\n[session.limits]\nhandoff_above_tokens = 400000\n",
        "\n[[session]]\nhandoff_above_tokens = 400000\n",
        // Commented out, or another key that ends in the name.
        "\n[session]\n# handoff_above_tokens = 400000\n",
        "\n# [session]\nhandoff_above_tokens = 400000\n",
        "\n[session]\nno_handoff_above_tokens = 400000\n",
        // Not a whole number of at least one token.
        "\n[session]\nhandoff_above_tokens = 0\n",
        "\n[session]\nhandoff_above_tokens = -400000\n",
        "\n[session]\nhandoff_above_tokens = 0400000\n",
        "\n[session]\nhandoff_above_tokens = 400000.5\n",
        "\n[session]\nhandoff_above_tokens = 4e5\n",
        "\n[session]\nhandoff_above_tokens = 400K\n",
        "\n[session]\nhandoff_above_tokens = \"400000\"\n",
        "\n[session]\nhandoff_above_tokens = 400000 tokens\n",
        "\n[session]\nhandoff_above_tokens =\n",
        "\n[session]\n",
    ] {
        let (dir, project) = boundary_project_with_config(config);
        let says = |context: u64| boundary_line_says(dir.path(), &project, context, BOUNDARY_LINE);
        assert_eq!(says(410_000), None, "{config:?}: under the hook's own line, silence");
        assert_eq!(
            says(760_400),
            Some(boundary_sentence(760).into()),
            "{config:?}: past the hook's own line"
        );
    }
}
