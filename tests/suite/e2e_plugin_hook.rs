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

/// A file in the cache that is executable and cannot run — what an
/// interrupted download leaves — is not the release: the hook fetches
/// again and replaces it, whether the pin is behind or already on it.
/// Before, `-x` was the whole test, the pin moved onto the file, and every
/// later session said only that prime failed.
#[test]
fn plugin_upgrade_refetches_a_binary_that_cannot_run() {
    use std::os::unix::fs::PermissionsExt;
    let tag = plugin_tag();
    for pinned_on_it in [false, true] {
        let home = tempfile::tempdir().unwrap();
        let project = adopter_behind(home.path());
        stage_release(home.path());
        let cached = home.path().join(".meshwork/versions").join(&tag).join("meshwork");
        std::fs::create_dir_all(cached.parent().unwrap()).unwrap();
        std::fs::write(&cached, b"\x7fELF\x02\x01\x01 cut short").unwrap();
        std::fs::set_permissions(&cached, std::fs::Permissions::from_mode(0o755)).unwrap();
        if pinned_on_it {
            std::fs::write(project.join(".meshwork-version"), format!("{tag}\n")).unwrap();
            std::fs::write(project.join("docs/meshwork/meshwork"), canonical_shim()).unwrap();
        }

        let out = run_hook(home.path(), &project);
        let stdout = stdout_text(&out);
        assert!(out.status.success(), "pinned_on_it={pinned_on_it}");
        let first = stdout.lines().next().unwrap_or_default();
        assert!(
            first.contains(&format!("is now at {tag}")) && first.contains("fetched the binary"),
            "pinned_on_it={pinned_on_it}: the first line says the binary was fetched: {stdout}"
        );
        assert!(!stdout.contains("prime failed"), "pinned_on_it={pinned_on_it}: {stdout}");
        assert!(!fetch_calls(home.path()).is_empty(), "the release was asked for again");
        let now = std::fs::read_to_string(&cached).unwrap_or_default();
        assert!(now.starts_with("#!/bin/sh\nexec "), "the cache holds the release: {now:?}");
    }

    // A release that arrives and cannot run is a failed fetch.
    let home = tempfile::tempdir().unwrap();
    let project = adopter_behind(home.path());
    let stage = home.path().join("stage");
    std::fs::create_dir_all(&stage).unwrap();
    std::fs::write(stage.join("meshwork"), b"\x7fELF\x02\x01\x01 cut short").unwrap();
    std::fs::set_permissions(stage.join("meshwork"), std::fs::Permissions::from_mode(0o755))
        .unwrap();
    let canned = home.path().join("canned");
    std::fs::create_dir_all(&canned).unwrap();
    let tar = std::process::Command::new("tar")
        .arg("-czf")
        .arg(canned.join(release_asset(&tag)))
        .arg("-C")
        .arg(&stage)
        .arg("meshwork")
        .status()
        .unwrap();
    assert!(tar.success());
    let stdout = stdout_text(&run_hook(home.path(), &project));
    let first = stdout.lines().next().unwrap_or_default();
    assert!(
        first.contains("could not fetch") && first.contains("does not run"),
        "a release that cannot run says so: {stdout}"
    );
    assert_eq!(
        std::fs::read_to_string(project.join(".meshwork-version")).unwrap(),
        format!("{OLD_TAG}\n"),
        "the pin stays"
    );
}
