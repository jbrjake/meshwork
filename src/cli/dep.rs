//! `meshwork dep add / dep rm <a> <b>` — or `<a> --needs <b>` (PLAN 1.1;
//! MW-B1): edge edits without opening the file. One frontmatter line
//! changes; guardrails refuse self-deps, duplicates, dangling same-repo
//! targets, and the edge that closes a cycle (`crate::cycle`). A cycle
//! that reaches the store another way — a merge, a hand edit — is lint's
//! to report (MW-B2).

use crate::edit::set_list;
use crate::parse::{ParsedTask, Status};
use crate::store::find_task_file;

/// What a new `needs` edge onto a live ask of this store just held.
struct Held {
    /// The repo the ask is addressed to.
    to: String,
    /// Whole days since the ask was filed, when its `created:` parses.
    age_days: Option<i64>,
    /// The dependent's status as the edge landed.
    dependent: Status,
}

impl Held {
    /// The ask `target` is, when it is one: a live task of this store
    /// carrying `to:`. A `repo#id` target is another store's task and is
    /// not read here; an ask already closed holds nothing.
    fn by(tasks_dir: &std::path::Path, target: &str, dependent: Status) -> Option<Self> {
        if target.contains('#') {
            return None;
        }
        let ParsedTask::Valid(ask) = crate::archive::locate(tasks_dir, target)?.parse() else {
            return None;
        };
        if !matches!(ask.status, Status::Open | Status::Doing | Status::Blocked) {
            return None;
        }
        let to = ask.to.as_deref()?;
        let today = crate::clock::today();
        Some(Self {
            to: to.split('#').next().unwrap_or(to).to_string(),
            age_days: ask
                .created
                .as_deref()
                .and_then(|created| crate::clock::days_between(created, &today))
                .map(|days| days.max(0)),
            dependent,
        })
    }

    /// The line under the success line: what `a` now waits on, and the
    /// edge to use instead when the work can run before the answer.
    fn line(&self, a: &str, target: &str) -> String {
        let filed = match self.age_days {
            Some(0) => ", filed today".to_string(),
            Some(1) => ", filed 1 day ago".to_string(),
            Some(days) => format!(", filed {days} days ago"),
            None => String::new(),
        };
        let state = if self.dependent == Status::Doing {
            format!("it is doing and stays in hand, held until {target} is done")
        } else {
            format!("it is held out of ready until {target} is done")
        };
        crate::cli::sanitize(&format!(
            "{a} now waits on an ask to {}{filed} \u{2014} {state}; if the work can run now, \
             relates is the edge: `dep rm {a} {target}`, then `set {a} --relates {target}`",
            self.to
        ))
    }
}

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

impl DepArgs {
    /// The task whose `needs:` line the call edits.
    pub(super) fn dependent(&self) -> &str {
        match &self.action {
            DepAction::Add(edge) | DepAction::Rm(edge) => &edge.a,
        }
    }
}

/// The guardrails on a new edge `a → target`, before anything is written:
/// no self-edge, no duplicate, a same-repo target that exists, and no
/// cycle closed.
fn refuse_bad_edge(
    root: &std::path::Path,
    a: &str,
    target: &str,
    needs: &[String],
) -> Result<(), String> {
    if target == a {
        return Err(format!("{a} cannot need itself"));
    }
    if needs.iter().any(|n| n == target) {
        return Err(format!("{a} already needs {target}"));
    }
    // A repo#id target is the registry's business (MW-B3): it is neither
    // looked up nor walked here.
    if target.contains('#') {
        return Ok(());
    }
    if find_task_file(&root.join("docs").join("meshwork"), target).is_none() {
        return Err(format!("needs target `{target}` not found in this repo"));
    }
    let store = crate::store::load_repo(root).map_err(|e| e.to_string())?;
    let edges = crate::cycle::needs_edges(&store);
    if let Some(path) = crate::cycle::closing(&edges, a, target) {
        return Err(format!(
            "{a} cannot need {target} — that closes a cycle: {} — nothing changed",
            path.join(" → ")
        ));
    }
    Ok(())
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
        refuse_bad_edge(&root, &edge.a, target, &needs)?;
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

    // An edge onto an ask holds the dependent on another repo's answer.
    // That is said, never refused: the edge is already written.
    let held = if adding {
        Held::by(&tasks_dir, target, task.status)
    } else {
        None
    };
    if json {
        let ask = held.as_ref().map(|h| {
            serde_json::json!({
                "to": h.to, "age_days": h.age_days, "dependent": h.dependent.as_str(),
            })
        });
        crate::cli::emit_json(
            "dep",
            &serde_json::json!({
                "action": verb_word, "a": edge.a, "needs": target,
                "now": needs, "ask": ask,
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
        if let Some(held) = &held {
            println!("{}", held.line(&edge.a, target));
        }
    }
    Ok(())
}
