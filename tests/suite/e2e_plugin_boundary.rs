// e2e part-file: the plugin's session-boundary hook. Past a context line it
// speaks at the two events the plugin can see: after a `close` it says the
// session hands off, and before a `start` it refuses the call once and lets
// the same start through when it is run again. The context size is the last
// main-thread usage record in the transcript; the verb is read from the
// hook input's `tool_input.command` and nowhere else. include!d from e2e.rs
// so test paths stay flat (`e2e::plugin_hook_session_boundary_speaks_at_close`);
// `plugin_root` is e2e_plugin_upgrade.rs's.

/// The line the hook draws for a store whose config names none.
const BOUNDARY_LINE: u64 = 750_000;

const BOUNDARY_SCRIPT: &str = "${CLAUDE_PLUGIN_ROOT}/hooks/session-boundary.sh";

/// The session the hook input names unless a test names another.
const BOUNDARY_SESSION: &str = "0f3c9a52-7d1e-4a55-9d1b-5a1f0c2e7b11";

/// Commit everything in the project, so the tree is clean until a test
/// dirties it.
fn boundary_commit(repo: &Path, message: &str) {
    let commit = ["commit", "-qm", message];
    let who = ["-c", "user.name=Fixture User", "-c", "user.email=fixture@example.invalid"];
    git(repo, &["add", "-A"]);
    git(repo, &[&who[..], &commit[..]].concat());
}

/// A shim that answers the one question the hook's line needs, the way the
/// binary does for a store that names none and has nothing ready, and no
/// other: the landing checklist has only git to ask.
const BOUNDARY_LINE_ONLY_SHIM: &str = "#!/bin/sh\n\
    [ \"$1 $2\" = 'ready --json' ] || exit 1\n\
    echo '{\"meshwork\":{\"version\":\"0.0.0\",\"schema\":2},\"verb\":\"ready\",\
    \"data\":{\"rows\":[],\"session\":{\"handoff_above_tokens\":null},\"total\":0}}'\n";

/// The alpha store as a session finds it: committed, behind the shim that
/// answers for its line alone.
fn boundary_project() -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, repo) = fixture_repo("alpha");
    checklist_shim(&repo, BOUNDARY_LINE_ONLY_SHIM);
    boundary_commit(&repo, "the store as the session found it");
    (dir, repo)
}

/// One assistant record the way Claude Code 2.1 writes it, a line per
/// clause here and one line in the transcript. The usage totals lead, and a
/// nested `iterations` list repeats their keys in another order: a reader
/// that takes the last match of a key, or sums every match, gets DECOY.
const BOUNDARY_ASSISTANT: &str = r#"
{"parentUuid":"d2b0579b","isSidechain":SIDECHAIN,
"message":{"model":"claude-fable-5-2","id":"msg_01","type":"message","role":"assistant",
"content":[{"type":"tool_use","id":"toolu_01","name":"Bash",
"input":{"command":"docs/meshwork/meshwork close mw-1","description":"Close the task"}}],
"stop_reason":"tool_use",
"usage":{"input_tokens":2,"cache_creation_input_tokens":2878,"cache_read_input_tokens":READ,
"output_tokens":378,"server_tool_use":{"web_search_requests":0},
"cache_creation":{"ephemeral_1h_input_tokens":DECOY,"ephemeral_5m_input_tokens":0},
"iterations":[{"input_tokens":DECOY,"output_tokens":378,"cache_read_input_tokens":DECOY,
"cache_creation_input_tokens":DECOY,"type":"message"}]}},
"requestId":"req_01","type":"assistant","uuid":"4b3c2a3f","sessionId":"s-1"}
"#;

/// A background subagent's result as the main transcript notes it: a
/// `usage` object that is not the session's context.
const BOUNDARY_ATTACHMENT: &str = r#"{"parentUuid":"4b3c2a3f","isSidechain":false,"attachment":{"type":"task_result","usage":{"totalTokens":DECOY,"toolUses":11,"durationMs":25267}},"type":"attachment","uuid":"9cbcc856"}"#;

/// A foreground subagent's result: a main-thread `user` record whose
/// `toolUseResult.usage` has the very shape of the session's own, and
/// counts the subagent's context.
const BOUNDARY_AGENT_RESULT: &str = r#"
{"parentUuid":"4b3c2a3f","isSidechain":false,"type":"user",
"message":{"role":"user","content":[{"tool_use_id":"toolu_02","type":"tool_result",
"content":[{"type":"text","text":"done"}]}]},
"toolUseResult":{"status":"completed","agentId":"a090510d","content":[{"type":"text","text":"done"}],
"totalDurationMs":536512,"totalTokens":DECOY,"totalToolUseCount":54,
"usage":{"input_tokens":2,"cache_creation_input_tokens":1080,"cache_read_input_tokens":DECOY,
"output_tokens":2906}},"uuid":"7dda4986"}
"#;

/// A record written a line per clause, as the one line a transcript holds.
fn boundary_one_line(record: &str) -> String {
    record.lines().map(str::trim).collect()
}

fn boundary_assistant(sidechain: bool, context: u64, decoy: u64) -> String {
    boundary_one_line(BOUNDARY_ASSISTANT)
        .replace("SIDECHAIN", &sidechain.to_string())
        .replace("READ", &(context - 2 - 2878).to_string())
        .replace("DECOY", &decoy.to_string())
}

/// A transcript whose session stands at `context` tokens. Every other
/// number in it sits on the far side of the line: an earlier turn, a
/// subagent's sidechain record, a subagent's result in both the forms the
/// main thread records, and a tool result that quotes a usage record as
/// text.
fn boundary_transcript(dir: &Path, context: u64) -> std::path::PathBuf {
    boundary_transcript_for(dir, context, BOUNDARY_LINE)
}

/// The same transcript for a store whose line is `line`, which the two
/// decoy sizes must have between them.
fn boundary_transcript_for(dir: &Path, context: u64, line: u64) -> std::path::PathBuf {
    assert!(100_000 < line && line < 900_000, "a decoy on each side of {line}");
    let decoy = if context > line { 100_000 } else { 900_000 };
    let quoted = serde_json::json!({
        "parentUuid": "4b3c2a3f",
        "isSidechain": false,
        "type": "user",
        "message": {"role": "user", "content": [{
            "tool_use_id": "toolu_01",
            "type": "tool_result",
            "content": boundary_assistant(false, decoy, decoy),
        }]},
    });
    let lines = [
        r#"{"parentUuid":null,"isSidechain":false,"type":"user","message":{"role":"user","content":"close it"},"uuid":"d2b0579b"}"#.to_string(),
        boundary_assistant(false, decoy, decoy),
        boundary_assistant(false, context, decoy),
        boundary_assistant(true, decoy, decoy),
        BOUNDARY_ATTACHMENT.replace("DECOY", &decoy.to_string()),
        boundary_one_line(BOUNDARY_AGENT_RESULT).replace("DECOY", &decoy.to_string()),
        quoted.to_string(),
    ];
    let path = dir.join(format!("transcript-{context}-{line}.jsonl"));
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    path
}

/// What Claude Code puts on the hook's stdin for one Bash call. The
/// response quotes both verbs, the way a verb's output or a file read does.
fn boundary_input(event: &str, command: &str, transcript: &Path) -> serde_json::Value {
    let mut input = serde_json::json!({
        "session_id": BOUNDARY_SESSION,
        "transcript_path": transcript,
        "cwd": "/somewhere/else",
        "permission_mode": "default",
        "hook_event_name": event,
        "tool_name": "Bash",
        "tool_input": {"command": command, "description": "Run a meshwork verb"},
        "tool_use_id": "toolu_01",
    });
    if event == "PostToolUse" {
        input["tool_response"] = serde_json::json!({
            "stdout": "next: docs/meshwork/meshwork start mw-2\n\"command\": \"docs/meshwork/meshwork close mw-9\"\n",
            "stderr": "",
            "interrupted": false,
            "isImage": false,
        });
    }
    input
}

/// Run the hook as Claude Code does: the script itself with the verb it is
/// registered for, the project named by `CLAUDE_PROJECT_DIR`, the event
/// JSON on stdin, from a directory that is not the project. It must exit 0
/// and print nothing or one JSON object. What the hook asks of git and of
/// the store sees this machine's configuration and registry no more than
/// any other test does.
fn boundary_says(project: &Path, verb: &str, input: &str) -> Option<serde_json::Value> {
    use std::io::Write as _;
    use std::process::Stdio;
    let mut child = std::process::Command::new(plugin_root().join("hooks/session-boundary.sh"))
        .arg(verb)
        .current_dir(project.parent().unwrap())
        .env("CLAUDE_PROJECT_DIR", project)
        .env("CLAUDE_PLUGIN_ROOT", plugin_root())
        .env("HOME", project)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("MESHWORK_PORTFOLIO")
        .env_remove("MESHWORK_AUTHOR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook script runs");
    // A hook that has nothing to say may exit before it reads its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success(),
        "{verb} hook exit {:?}; stderr: {}\ninput: {input}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    if stdout.trim().is_empty() {
        return None;
    }
    Some(serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("not one JSON object ({e}):\n{stdout}")))
}

/// The hook's answer to one command, asked with the input on one line and
/// again the way a formatter writes it; the two must agree.
fn boundary_close_says(project: &Path, command: &str, transcript: &Path) -> Option<serde_json::Value> {
    let input = boundary_input("PostToolUse", command, transcript);
    let compact = boundary_says(project, "close", &input.to_string());
    let pretty = boundary_says(project, "close", &serde_json::to_string_pretty(&input).unwrap());
    assert_eq!(compact, pretty, "`{command}`: one answer for both input layouts");
    compact
}

fn boundary_sentence(context_k: u64) -> String {
    boundary_sentence_above(context_k, BOUNDARY_LINE / 1000)
}

/// The sentence in a store whose line is `line_k` thousand tokens.
fn boundary_sentence_above(context_k: u64, line_k: u64) -> String {
    format!(
        "meshwork: context is {context_k}K tokens; this store hands off above {line_k}K \u{2014} \
         write the handoff on the next task and stop; do not start another."
    )
}

/// After a `close` past the line the hook adds one sentence to the agent's
/// context: the size it read, the line, and what the session does now. At
/// the line or under it, nothing. The size is the last main-thread usage
/// record's, whatever else in the transcript carries a number.
#[test]
fn plugin_hook_session_boundary_speaks_at_close() {
    let (dir, project) = boundary_project();
    let past = boundary_transcript(dir.path(), 760_400);
    let at = boundary_transcript(dir.path(), BOUNDARY_LINE);
    let under = boundary_transcript(dir.path(), 740_000);
    for command in [
        "docs/meshwork/meshwork close az-k7f3",
        "cd /repo && ./docs/meshwork/meshwork close az-k7f3 2>&1; echo \"exit $?\"",
        "git add -A; MESHWORK_TRUST=1 ./meshwork close az-k7f3 --waive \"the gate is down\"",
        "git status --short\n/repo/docs/meshwork/meshwork close az-k7f3 | tail -n 3",
        "test -f Cargo.lock || docs/meshwork/meshwork close az-k7f3",
        "out=$(docs/meshwork/meshwork close az-k7f3 2>&1)",
    ] {
        let said = boundary_close_says(&project, command, &past)
            .unwrap_or_else(|| panic!("`{command}` past the line: the hook speaks"));
        assert_eq!(
            said,
            serde_json::json!({"hookSpecificOutput": {
                "hookEventName": "PostToolUse",
                "additionalContext": boundary_sentence(760),
            }}),
            "`{command}`"
        );
        for (name, transcript) in [("at", &at), ("under", &under)] {
            assert_eq!(
                boundary_close_says(&project, command, transcript),
                None,
                "`{command}` {name} the line: silence"
            );
        }
    }
    // One token past the line: every term of the sum is counted.
    let just_past = boundary_transcript(dir.path(), BOUNDARY_LINE + 1);
    let said = boundary_close_says(&project, "docs/meshwork/meshwork close az-k7f3", &just_past);
    assert_eq!(
        said.map(|v| v["hookSpecificOutput"]["additionalContext"].clone()),
        Some(boundary_sentence(750).into()),
        "one token past the line"
    );
}

/// Only a command that runs the verb counts. A command that names it inside
/// a message, a pattern or another verb's argument is not a close or a
/// start, and neither is the output the hook input carries beside it.
#[test]
fn plugin_hook_session_boundary_reads_the_command_alone() {
    let (dir, project) = boundary_project();
    let past = boundary_transcript(dir.path(), 760_400);
    for command in [
        "docs/meshwork/meshwork show az-k7f3",
        "git commit -m \"chore(store): docs/meshwork/meshwork VERB az-k7f3\"",
        "echo \"then run: docs/meshwork/meshwork VERB az-k7f3\"",
        "docs/meshwork/meshwork comment az-k7f3 \"meshwork VERB az-9 failed\"",
        "grep -rn 'meshwork VERB' docs/",
        "docs/meshwork/meshwork VERB --help",
        "othermeshwork VERB az-k7f3",
        "docs/meshwork/meshwork VERBs az-k7f3",
    ] {
        let close = command.replace("VERB", "close");
        assert_eq!(boundary_close_says(&project, &close, &past), None, "`{close}` is no close");
        let start = command.replace("VERB", "start");
        let input = boundary_input("PreToolUse", &start, &past).to_string();
        assert_eq!(boundary_says(&project, "start", &input), None, "`{start}` is no start");
    }
    assert!(
        !project.join("docs/meshwork/.cache/session-boundary").exists(),
        "nothing was refused, so nothing is remembered"
    );
}

fn boundary_refusal(context_k: u64, id: &str) -> serde_json::Value {
    serde_json::json!({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": format!(
            "{} To start {id} anyway, say why and run the same start again.",
            boundary_sentence(context_k)
        ),
    }})
}

/// Before a `start` past the line the hook refuses the call with the same
/// sentence and the way past it: the same start, run again, goes through.
/// What was refused is remembered per session and per task, in the store's
/// gitignored cache.
#[test]
fn plugin_hook_session_boundary_refuses_a_start_once() {
    let (dir, project) = boundary_project();
    let past = boundary_transcript(dir.path(), 812_000);
    let under = boundary_transcript(dir.path(), 300_000);
    let start = |command: &str, transcript: &Path, session: Option<&str>, pretty: bool| {
        let mut input = boundary_input("PreToolUse", command, transcript);
        if let Some(session) = session {
            input["session_id"] = session.into();
        }
        let text = if pretty { serde_json::to_string_pretty(&input).unwrap() } else { input.to_string() };
        boundary_says(&project, "start", &text)
    };
    let first = "docs/meshwork/meshwork start az-k7f3";
    assert_eq!(start(first, &under, None, false), None, "under the line a start is a start");
    assert_eq!(start(first, &past, None, false), Some(boundary_refusal(812, "az-k7f3")));
    assert_eq!(start(first, &past, None, false), None, "the same start again goes through");
    assert_eq!(
        start("cd /repo && ./docs/meshwork/meshwork start az-k7f3 2>&1 | tail", &past, None, true),
        None,
        "and stays through, however the command is spelled"
    );
    assert_eq!(
        start("docs/meshwork/meshwork start az-m2p9", &past, None, true),
        Some(boundary_refusal(812, "az-m2p9")),
        "another task is another refusal"
    );
    assert_eq!(
        start(first, &past, Some("another-session"), false),
        Some(boundary_refusal(812, "az-k7f3")),
        "another session has overridden nothing"
    );
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain", "--", "docs/meshwork/.cache"])
        .current_dir(&project)
        .output()
        .unwrap();
    let listed = String::from_utf8(status.stdout).unwrap();
    assert!(
        project.join("docs/meshwork/.cache/session-boundary").is_file()
            && !listed.contains("session-boundary"),
        "the memory is a gitignored file in the store's cache; git status: {listed:?}"
    );
}

/// The hook speaks only where it can know: in the main session, with a
/// transcript that holds a usage record of the session's own. Anywhere else
/// it exits 0 in silence. Where nothing can remember a refusal — the
/// session's project has no store, or the store's cache cannot be written —
/// a start gets the sentence and goes ahead, since a refusal nothing
/// remembers could never be passed.
#[test]
fn plugin_hook_session_boundary_keeps_quiet_elsewhere() {
    let (dir, project) = boundary_project();
    let past = boundary_transcript(dir.path(), 760_400);
    let close = "docs/meshwork/meshwork close az-k7f3";
    let start = "docs/meshwork/meshwork start az-k7f3";
    let both = |project: &Path, edit: &dyn Fn(&mut serde_json::Value)| {
        let mut closing = boundary_input("PostToolUse", close, &past);
        let mut starting = boundary_input("PreToolUse", start, &past);
        edit(&mut closing);
        edit(&mut starting);
        [
            boundary_says(project, "close", &closing.to_string()),
            boundary_says(project, "start", &starting.to_string()),
        ]
    };

    let spoken = |event: &str| {
        Some(serde_json::json!({"hookSpecificOutput": {
            "hookEventName": event,
            "additionalContext": boundary_sentence(760),
        }}))
    };

    assert_eq!(
        both(&project, &|input| input["agent_id"] = "agent-a090510d".into()),
        [None, None],
        "inside a subagent the boundary is not its to hear"
    );
    assert_eq!(
        both(&project, &|input| input["transcript_path"] = "/nowhere/transcript.jsonl".into()),
        [None, None],
        "a transcript that is not there"
    );
    assert_eq!(
        both(&project, &|input| {
            input.as_object_mut().unwrap().remove("transcript_path");
        }),
        [None, None],
        "an input that names no transcript"
    );
    let empty = dir.path().join("no-usage.jsonl");
    std::fs::write(&empty, BOUNDARY_ATTACHMENT.replace("DECOY", "900000") + "\n").unwrap();
    assert_eq!(
        both(&project, &|input| input["transcript_path"] = empty.to_str().unwrap().into()),
        [None, None],
        "a transcript with no usage record of the session's own"
    );

    // A session rooted above its repos, working one of them by path.
    let bare = dir.path().join("no-store");
    std::fs::create_dir_all(&bare).unwrap();
    for run in ["first", "again"] {
        assert_eq!(
            both(&bare, &|_| {}),
            [spoken("PostToolUse"), spoken("PreToolUse")],
            "{run}, in a project without a store: the sentence at both, no refusal"
        );
    }
    assert!(!bare.join("docs").exists(), "and nothing is written into that project");

    let cache = project.join("docs/meshwork/.cache");
    std::fs::remove_dir_all(&cache).unwrap();
    std::fs::write(&cache, "not a directory\n").unwrap();
    let input = boundary_input("PreToolUse", start, &past).to_string();
    assert_eq!(
        boundary_says(&project, "start", &input),
        Some(serde_json::json!({"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "additionalContext": format!(
                "{}\n- 2 paths under docs/meshwork are uncommitted",
                boundary_sentence(760)
            ),
        }})),
        "no cache to remember a refusal in: the sentence, and the start goes ahead; \
         the cache this test broke is what git reports"
    );
}

/// The manifest is what makes the script a hook: `close` after a Bash call
/// and `start` before one, each filtered to commands that name its verb so
/// the script is not spawned for every other Bash call.
#[test]
fn plugin_hook_session_boundary_is_registered() {
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(plugin_root().join(".claude-plugin/plugin.json")).unwrap(),
    )
    .unwrap();
    for (event, verb) in [("PostToolUse", "close"), ("PreToolUse", "start")] {
        let matchers = manifest["hooks"][event]
            .as_array()
            .unwrap_or_else(|| panic!("plugin.json registers no {event} hook"));
        let handlers: Vec<&serde_json::Value> = matchers
            .iter()
            .filter(|m| m["matcher"] == "Bash")
            .filter_map(|m| m["hooks"].as_array())
            .flatten()
            .filter(|h| h["command"] == BOUNDARY_SCRIPT)
            .collect();
        assert_eq!(handlers.len(), 1, "{event}: one Bash handler runs the boundary script");
        let handler = handlers[0];
        assert_eq!(handler["type"], "command", "{event}");
        assert_eq!(handler["args"], serde_json::json!([verb]), "{event}: the script is told its verb");
        assert_eq!(
            handler["if"],
            format!("Bash(*meshwork {verb} *)"),
            "{event}: filtered to commands naming the verb"
        );
    }
}
