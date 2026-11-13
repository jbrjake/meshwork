//! `meshwork dep add / dep rm <a> <b>` — or `<a> --needs <b>` (PLAN 1.1;
//! MW-B1): edge edits without opening the file. One frontmatter line
//! changes; guardrails refuse self-deps, duplicates, and dangling same-repo
//! targets (cycles stay lint's job, MW-B2).

use crate::edit::set_list;
use crate::parse::ParsedTask;
use crate::store::find_task_file;

#[derive(clap::Args)]
pub(crate) struct DepArgs {
    #[command(subcommand)]
    action: DepAction,
}

#[derive(clap::Subcommand)]
enum DepAction {
    /// Add a hard dependency: <a> needs <b>.
    Add(EdgeArgs),
    /// Remove a hard dependency.
    Rm(EdgeArgs),
}

#[derive(clap::Args)]
struct EdgeArgs {
    /// The depending task.
    a: String,
    /// The task it needs — the same as `--needs <ID>`.
    b: Option<String>,
    /// The dependency target (`repo#id` crosses repos).
    #[arg(long, value_name = "ID")]
    needs: Option<String>,
}

pub(crate) fn run(args: &DepArgs, json: bool) -> Result<(), String> {
    let (edge, adding) = match &args.action {
        DepAction::Add(e) => (e, true),
        DepAction::Rm(e) => (e, false),
    };
    let verb_word = if adding { "add" } else { "rm" };
    // The target is the second id or the flag: one edge per call, so both
    // at once must name the same task.
    let target = match (&edge.needs, &edge.b) {
        (Some(flag), Some(bare)) if flag != bare => {
            return Err(format!(
                "dep {verb_word} got two targets, `{bare}` and `--needs {flag}` — \
                 one edge per call"
            ))
        }
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => {
            return Err(format!(
                "dep {verb_word} needs a target: meshwork dep {verb_word} {} <id>",
                edge.a
            ))
        }
    };
    let root = crate::cli::require_store_root()?;
    let tasks_dir = root.join("docs").join("meshwork");
    let Some(located) = crate::archive::locate(&tasks_dir, &edge.a) else {
        return Err(format!("{} not found", edge.a));
    };
    let task = match located.parse() {
        ParsedTask::Valid(t) => t,
        ParsedTask::Invalid(inv) => {
            return Err(format!(
                "{} is invalid ({}) — repair first",
                edge.a, inv.error
            ))
        }
    };

    let mut needs = task.needs.clone();
    if adding {
        if target == &edge.a {
            return Err(format!("{} cannot need itself", edge.a));
        }
        if needs.contains(target) {
            return Err(format!("{} already needs {target}", edge.a));
        }
        // Same-repo targets must exist; repo#id targets are the registry's
        // business (MW-B3) and stay unchecked here.
        if !target.contains('#') && find_task_file(&tasks_dir, target).is_none() {
            return Err(format!("needs target `{target}` not found in this repo"));
        }
        needs.push(target.clone());
    } else {
        let before = needs.len();
        needs.retain(|n| n != target);
        if needs.len() == before {
            return Err(format!("{} does not need {target}", edge.a));
        }
    }

    let text = located.read()?;
    // set_list/remove_scalar are block-aware: a hand-written or batch-
    // imported block-style `needs:` collapses cleanly instead of leaving
    // its old `  - item` lines stranded under the new flow line.
    let text = if needs.is_empty() {
        crate::edit::remove_scalar(&text, "needs")?
    } else {
        set_list(&text, "needs", &needs)?
    };
    located.write(&text)?;

    if json {
        crate::cli::emit_json(
            "dep",
            &serde_json::json!({
                "action": verb_word, "a": edge.a, "needs": target,
                "now": needs,
            }),
        );
    } else {
        // The success line models the flag, so the next call is a copy.
        let did = if adding { "added" } else { "removed" };
        println!(
            "{} --needs {target} {did} (now: [{}])",
            edge.a,
            needs.join(", ")
        );
    }
    Ok(())
}
