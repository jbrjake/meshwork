// e2e part-file: when the plugin's SessionStart hook leaves the digest to
// the project, and what it says when it does. Only a hook `command` that
// runs prime counts as a per-repo prime; a permission rule naming the same
// words is not one. A hook that yields names the settings file it yields
// to, so a start without a digest is never silent. include!d from e2e.rs so
// test paths stay flat (`e2e::plugin_hook_primes_despite_allow_rule`); the
// harness is e2e_plugin_upgrade.rs's.

/// One adopter's settings, and what the hook must make of them.
struct PluginHookCase {
    name: &'static str,
    /// File name under `.claude/`, and its text.
    settings: (&'static str, &'static str),
    /// The settings file the hook yields to; `None` when it must prime.
    yields_to: Option<&'static str>,
}

/// The allow-rule alone, the way sessions write it into the gitignored
/// local settings.
const PLUGIN_HOOK_RULE_ALONE: &str = r#"{
  "permissions": {
    "allow": [
      "Bash(docs/meshwork/meshwork prime *)"
    ]
  }
}
"#;

/// The allow-rule beside a hook that runs something else, on one line: a
/// match that ran from `"command"` to the end of the line would take the
/// rule for the command's text.
const PLUGIN_HOOK_RULE_AFTER_OTHER_HOOK: &str = r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"echo hello"}]}]},"permissions":{"allow":["Bash(docs/meshwork/meshwork prime *)"]}}
"#;

/// The per-repo prime hook as adopters carry it, on one line.
const PLUGIN_HOOK_OWN_PRIME: &str = r#"{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"\"$CLAUDE_PROJECT_DIR\"/docs/meshwork/meshwork prime 2>/dev/null || true"}]}]}}
"#;

/// The same hook the way an editor formats it, the rule beside it.
const PLUGIN_HOOK_OWN_PRIME_PRETTY: &str = r#"{
  "permissions": {
    "allow": ["Bash(docs/meshwork/meshwork prime *)"]
  },
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          {
            "type": "command",
            "command" : "docs/meshwork/meshwork prime"
          }
        ]
      }
    ]
  }
}
"#;

fn plugin_hook_cases() -> Vec<PluginHookCase> {
    vec![
        PluginHookCase {
            name: "the allow-rule alone",
            settings: ("settings.local.json", PLUGIN_HOOK_RULE_ALONE),
            yields_to: None,
        },
        PluginHookCase {
            name: "the allow-rule after a hook that runs something else",
            settings: ("settings.json", PLUGIN_HOOK_RULE_AFTER_OTHER_HOOK),
            yields_to: None,
        },
        PluginHookCase {
            name: "a SessionStart command that runs prime",
            settings: ("settings.json", PLUGIN_HOOK_OWN_PRIME),
            yields_to: Some(".claude/settings.json"),
        },
        PluginHookCase {
            name: "the same command, formatted, in the local settings",
            settings: ("settings.local.json", PLUGIN_HOOK_OWN_PRIME_PRETTY),
            yields_to: Some(".claude/settings.local.json"),
        },
    ]
}

/// The hook's stdout on one run; the run must exit 0.
fn plugin_hook_stdout(name: &str, home: &Path, project: &Path) -> String {
    let out = run_hook(home, project);
    assert!(
        out.status.success(),
        "{name}: hook exit {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    stdout_text(&out)
}

/// A permission rule that names `docs/meshwork/meshwork prime` silenced the
/// digest in every repo whose sessions had written one. The hook primes
/// unless a hook `command` runs prime, and when one does it says which file
/// it yields to: after the change line on the run that upgrades, alone on
/// every run after.
#[test]
fn plugin_hook_primes_despite_allow_rule() {
    for case in plugin_hook_cases() {
        let name = case.name;
        let home = tempfile::tempdir().unwrap();
        stage_release(home.path());
        let project = adopter_as_left(
            home.path(),
            Some(("docs/meshwork/meshwork", STALE_SHIM)),
            false,
        );
        std::fs::create_dir_all(project.join(".claude")).unwrap();
        std::fs::write(project.join(".claude").join(case.settings.0), case.settings.1).unwrap();

        let upgrading = plugin_hook_stdout(name, home.path(), &project);
        let current = plugin_hook_stdout(name, home.path(), &project);
        let first = upgrading.lines().next().unwrap_or_default();
        assert!(
            first.contains("commit .meshwork-version and docs/meshwork/meshwork"),
            "{name}: the change line leads the run that upgrades:\n{upgrading}"
        );
        let Some(file) = case.yields_to else {
            for (run, stdout) in [("upgrading", &upgrading), ("current", &current)] {
                assert!(
                    stdout.contains("alpha \u{2014} ") && stdout.contains(" open"),
                    "{name}, {run}: the digest arrives:\n{stdout}"
                );
                assert!(!stdout.contains("yielding to"), "{name}, {run}: nothing to yield to:\n{stdout}");
            }
            continue;
        };
        let lines: Vec<&str> = upgrading.lines().collect();
        assert_eq!(lines.len(), 2, "{name}: the change line, then the yield line:\n{upgrading}");
        assert!(
            lines[1].contains("yielding to") && lines[1].contains(file),
            "{name}: the yield line names {file}:\n{upgrading}"
        );
        assert_eq!(
            current.lines().collect::<Vec<_>>(),
            vec![lines[1]],
            "{name}: a current project gets the yield line alone, never silence:\n{current}"
        );
    }
}
