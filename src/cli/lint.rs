//! `meshwork lint [--fix] [<id>] [--session]` (PLAN 0.9): report every
//! structural finding; `--fix` repairs exactly the mechanical damage
//! (`lint_fix`). Modeling errors (cycles, missing reasons, dangling refs)
//! stay human problems. An id or `--session` scopes the rows and the
//! repairs to what was asked (`lint_scope`); the count is the store's.

use super::lint_scope::Scope;
use crate::lint::{lint_store, Finding, Severity};
use crate::parse::ParsedTask;
use crate::store::{load_repo, RepoStore};
use std::path::Path;

#[derive(clap::Args)]
pub(crate) struct LintArgs {
    /// One task: its findings alone and, with --fix, its repairs alone.
    #[arg(conflicts_with = "session")]
    id: Option<String>,
    /// Repair what is mechanical, logged in the file it touches: duplicate
    /// keys and duplicate ids, lines a merge stranded in the frontmatter,
    /// content strayed past the tail sections, a
    /// task on the wrong side of archive/ and an archive past its loose-file
    /// threshold, a `../` docs path to a registered repo, the union
    /// attribute lines, a stale shim.
    #[arg(long)]
    fix: bool,
    /// The tasks this session wrote to: their findings alone and, with
    /// --fix, their repairs alone.
    #[arg(long)]
    session: bool,
    /// One code's report: its rows alone (a folded code such as verify-shell
    /// unfolded, a heuristic's note first) and the store's totals.
    #[arg(long, value_name = "code")]
    explain: Option<String>,
}

impl LintArgs {
    /// Whether this run repairs, and so writes.
    pub(super) fn fixes(&self) -> bool {
        self.fix
    }
}

/// Heuristic findings and what they judge — printed above the rows on
/// `--explain <code>`, because a warning that cannot say what it cannot
/// know is a warning nobody can weigh.
const EXPLAINED: &[(&str, &str)] = &[
    (
        "verify-self-satisfying",
        "a `contains` or bare grep whose target is the task's own file is judged satisfiable \
         by whoever writes the file, unless its pattern is a date-first line (the director-marker \
         idiom: only an appended, dated line matches). The year may be a literal or a class \
         (`2026-`, `20[0-9]{2}-`, `\\d{4}-`); a class still matches after the year turns. \
         Lexical — it sees the shape of the verify, never who will write the file.",
    ),
    (
        "ruling-without-quote",
        "a live task whose body, handoff or comments say `director ruled`, `director ruling` or \
         `DIRECTOR CALL` (or the same with `owner`, the word many stores hold) with no quoted \
         span anywhere is flagged: a ruling rests on the director's words, and a paraphrase \
         wears the authority without the evidence. Lexical — a quote of anything satisfies it.",
    ),
    (
        "director-gate-in-prose",
        "a live task whose block reason, handoff or body says the work waits on the director \
         (`director's call`, `waits on the director`, `ask the director`, `director decision \
         needed`, a read-back owed before code), or whose verify waits for a line they sign \
         (`director ruled`, `director:`), and which holds no question for the director and has \
         no answered one in its log. Every phrase is read with `owner` too, the word many \
         stores hold. A body is read a sentence at a time, and a sentence that records what \
         the director said is no hold: one with a date, `RATIFIED` or `verbatim`, a phrase \
         inside a quotation or a code span, or a phrase after an `if`. \
         `block <id> --director \"<question>\"` is the record: prime then leads with the \
         question. Lexical — it cannot tell a hold the director placed themselves from one \
         they were never asked about.",
    ),
    (
        "implicit-edge",
        "a live task names live work in its body, handoff, a comment or a log entry with no \
         edge of any kind between them. A log entry `lint --fix` wrote is machine provenance \
         and never counts. Lexical — it sees the id, never whether an edge was meant.",
    ),
    (
        "ready-stale",
        "a ready task — open, every `needs:` target terminal, no live child — that became \
         ready longer ago than the triage age (`[decay] triage_days` in config.toml, 14 when \
         unset), while a task filed after that moment was started or closed. Ready since is \
         the latest of the task's filing, its own last return to `open`, its last needed task \
         going terminal and its last child going terminal. An ask is never counted, and the \
         count is a floor: work filed earlier and released later is not in it. It cannot tell \
         a task parked on purpose from one nobody saw become ready.",
    ),
    (
        "shim-stale",
        "the committed shim `docs/meshwork/meshwork` is not the canonical text the plugin \
         ships, or is not executable, and every verb in a pinned project runs through it. \
         `lint --fix` rewrites it; the plugin's session-start hook does the same at every \
         session start. The lines below are the shim's (-) against the canonical ones (+).",
    ),
];

/// Findings the text report folds into one line — noise by volume, not
/// by nature: the ids are a `--explain` away, the JSON keeps every row.
/// Code, singular noun, plural noun.
const FOLDED: &[(&str, &str, &str)] = &[
    (
        "verify-shell",
        "legacy shell verify",
        "legacy shell verifies",
    ),
    (
        "implicit-edge",
        "edgeless live mention",
        "edgeless live mentions",
    ),
    (
        "ready-stale",
        "task ready past the triage age while later work was taken",
        "tasks ready past the triage age while later work was taken",
    ),
];

pub(crate) fn run(args: &LintArgs, json: bool) -> Result<(), String> {
    if let Some(code) = args.explain.as_deref() {
        refuse_unknown_code(code)?;
    }
    let root = crate::cli::require_store_root()?;
    let mut store = load_repo(&root).map_err(|e| e.to_string())?;
    let scope = Scope::resolve(&store, args.id.as_deref(), args.session)?;

    let mut left = Vec::new();
    if args.fix {
        left = super::lint_fix::run(&store, &scope, json)?;
        store = load_repo(&root).map_err(|e| e.to_string())?;
        if !json {
            name_unrepaired(&store, &scope);
        }
    }

    let mut findings = lint_store(&store);
    // Registry-aware checks (mw-mrjccx2) join when a portfolio is named —
    // `MESHWORK_PORTFOLIO=<dir>` until M2 wires proper discovery. A named
    // but broken registry is a loud error, never a silent skip.
    if let Some(portfolio) = std::env::var_os("MESHWORK_PORTFOLIO").filter(|v| !v.is_empty()) {
        let registry = crate::registry::load(Path::new(&portfolio))?;
        findings.extend(crate::registry_hygiene::registry_findings(
            &registry, &store,
        ));
        let sequence = crate::registry::load_sequence(Path::new(&portfolio))?;
        findings.extend(crate::registry_hygiene::sequence_findings(
            &registry, &sequence,
        ));
        findings.sort();
        findings.dedup();
    }
    // The counts are the store's whatever the scope: a scope picks rows.
    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let warnings = findings.len() - errors;
    let shown: Vec<&Finding> = findings.iter().filter(|f| scope.shows(f)).collect();
    let errors_shown = shown
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();

    if json {
        let list: Vec<_> = shown
            .iter()
            .map(|f| {
                serde_json::json!({
                    "severity": f.severity.as_str(),
                    "code": f.code,
                    "subject": f.subject,
                    "message": f.message,
                })
            })
            .collect();
        let mut data =
            serde_json::json!({ "errors": errors, "warnings": warnings, "findings": list });
        if let Some(tasks) = scope.tasks() {
            data["scope"] = serde_json::json!({ "tasks": tasks });
            if args.fix {
                data["left"] = serde_json::json!(left);
            }
        }
        crate::cli::emit_json("lint", &data);
    } else if let Some(code) = args.explain.as_deref() {
        explain_report(&shown, code, errors, warnings);
        if code == "shim-stale" && shown.iter().any(|f| f.code == code) {
            for line in crate::lint_shim::diff_lines(&store.root) {
                println!("{}", crate::cli::sanitize(&line));
            }
        }
    } else if let Some(counted) = scope.counted(shown.len()) {
        // A scope's rows are few: nothing folds, and the line under them
        // says how the whole store fared.
        for f in &shown {
            print_row(f);
        }
        println!("{counted} \u{2014} {errors} error(s), {warnings} warning(s) in all");
    } else {
        // The legacy-shell rows fold (mw-4n00yte): 274 identical lines
        // on the busiest store buried every other signal.
        let folds = |code: &str| FOLDED.iter().any(|(c, _, _)| *c == code);
        for f in shown.iter().filter(|f| !folds(&f.code)) {
            print_row(f);
        }
        for (code, one, many) in FOLDED {
            let n = shown.iter().filter(|f| f.code == *code).count();
            if n > 0 {
                let noun = if n == 1 { one } else { many };
                println!("{n} {noun} \u{2014} lint --explain {code}");
            }
        }
        println!("{errors} error(s), {warnings} warning(s)");
    }
    // The exit is the store's too. An error the scope kept off the screen
    // is said to be elsewhere: a failure with no row under it is a dead end.
    if errors == 0 {
        return Ok(());
    }
    Err(match errors - errors_shown {
        0 => format!("{errors} lint error(s)"),
        elsewhere => format!(
            "{errors} lint error(s), {elsewhere} outside what was asked \u{2014} `lint` lists them"
        ),
    })
}

/// What no fixer mends is said plainly, by name — a file the pass could
/// have written and that still fails to parse is a human's problem, not a
/// silent one.
fn name_unrepaired(store: &RepoStore, scope: &Scope) {
    for entry in &store.entries {
        let ParsedTask::Invalid(inv) = &entry.parsed else {
            continue;
        };
        if scope.holds(&inv.id) {
            let reason = inv.error.lines().next().unwrap_or_default();
            println!(
                "cannot repair {}: {}",
                crate::cli::sanitize(&inv.id),
                crate::cli::sanitize(reason)
            );
        }
    }
}

fn print_row(f: &Finding) {
    println!(
        "{}[{}] {}: {}",
        f.severity.as_str(),
        f.code,
        crate::cli::sanitize(&f.subject),
        crate::cli::sanitize(&f.message)
    );
}

/// A code lint does not have is refused: `no <code> findings` under a
/// misspelt code would read as a clean store. The codes it resembles are
/// named, or all of them when it resembles none.
fn refuse_unknown_code(code: &str) -> Result<(), String> {
    if crate::lint_codes::known(code) {
        return Ok(());
    }
    let near = crate::lint_codes::near(code);
    let (lead, list) = if near.is_empty() {
        ("the codes", crate::lint_codes::CODES.join(", "))
    } else {
        ("nearest", near.join(", "))
    };
    Err(format!(
        "lint has no code `{}` \u{2014} {lead}: {list}",
        crate::cli::sanitize(code)
    ))
}

/// `--explain <code>` is one code's report (mw-4ccvmff): the heuristic's
/// note first when it has one, then that code's rows alone — a folded
/// code unfolds here — then a count that still says how the whole store
/// fared. No rows: say so and name the codes the report does carry, so a
/// mistyped code is never a blank screen or, as before, the whole report
/// printed unchanged.
fn explain_report(findings: &[&Finding], code: &str, errors: usize, warnings: usize) {
    let code = crate::cli::sanitize(code);
    if let Some((_, what)) = EXPLAINED.iter().find(|(c, _)| *c == code) {
        println!("{code}: {what}\n");
    }
    let rows: Vec<&Finding> = findings
        .iter()
        .copied()
        .filter(|f| f.code == code)
        .collect();
    if rows.is_empty() {
        let mut codes: Vec<&str> = findings.iter().map(|f| f.code.as_str()).collect();
        codes.sort_unstable();
        codes.dedup();
        let list = if codes.is_empty() {
            "none".to_string()
        } else {
            codes.join(", ")
        };
        println!("no {code} findings; codes in this report: {list}");
    }
    for f in &rows {
        print_row(f);
    }
    let noun = if rows.len() == 1 {
        "finding"
    } else {
        "findings"
    };
    println!(
        "{} {code} {noun} \u{2014} {errors} error(s), {warnings} warning(s) in all",
        rows.len()
    );
}
