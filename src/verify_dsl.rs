//! Declarative verify grammar (mw-sascrgs; DESIGN §12b, MW-E5): the
//! parse-only stage of retiring raw `sh -c`. A `verify:` string that
//! leads with a DSL keyword parses into predicates; parsing gives shell
//! metacharacters no meaning at all — they are just characters that fail
//! a class. Keyword-led text that does not parse REFUSES (`Malformed`) —
//! it never silently downgrades to shell, because that downgrade would
//! reopen exactly the drive-by hole the DSL closes. Everything else is
//! `LegacyShell` for the per-clone trust gate. No execution lives here.
//!
//! Grammar:
//! ```text
//! verify   := predicate | "all(" predicate ("," predicate)* ")"
//! predicate:= "exists" path-or-glob | "absent" path
//!           | "contains" path (literal | "/" regex "/")
//!           | "lacks" path (literal | "/" regex "/")
//!           | "run" ["on=" platform] tool-argv
//!           | "children" "done"
//! ```
//! `on=` names the platform a `run`'s pass must come from; its own
//! grammar is `verify_on`'s, and it never joins the argv.
//! `children done` reads the store, never a path: it holds when no task
//! naming this one as `parent:` is live, and refuses a task nothing names.
//! Paths are repo-relative: no leading `/` or `-`, no `..` segment; an
//! `exists` path may carry one `*` inside its last segment (MW-N4).
//! Tool argvs are per-tool grammars, not an argv[0] allowlist
//! (Cursor GHSA-hf2x-r83r-qw5q / Flowise: allowlists fall to argument
//! injection) — today `cargo test|build|fmt`, every arg in a tight
//! character class with no leading dash; `package=<crate>` and
//! `target=<name>` are the dash-free spellings of `-p`/`--test`, which
//! the executor — never this parser — writes into the argv as
//! `--package=<crate>`/`--test=<name>`, flag and value in one element
//! (MW-N1/N2); `manifest=<path>` is `--manifest-path` the same way, its
//! value a repo-relative path to a `Cargo.toml` (MW-N6).
//! A regex pattern is kept as written and compiled here: one that does
//! not compile can never match, so it refuses where it is authored and
//! not at close.

use crate::verify_on::On;

/// The grammar as help text — printed by `verify --help` and
/// `close --help`, so the shapes that close accepts are one `--help`
/// away instead of a defect report (mw-8e769q0).
pub const GRAMMAR_HELP: &str = "Verify grammar (the close gate; one predicate, or all(p, p, ...)):
  exists <path>                the repo-relative path exists (one * allowed in the last segment)
  absent <path>                the path does not exist
  contains <path> <token>      the file contains the literal token
  contains <path> /<regex>/    the file matches the regex (grep-like: ^ $ anchor lines;
                               lead with (?s) to let . cross a line wrap)
  lacks <path> <token|/regex/> the file exists and does not match — a missing file refuses
  run cargo test|build|fmt <args...>   spawned argv-style, never a shell; args carry
                               no leading dash (letters, digits, _ . : / = -);
                               package=<crate> and target=<name> spell -p and --test;
                               manifest=<path> names a second workspace's Cargo.toml
  run on=<platform>[-<arch>[-<range>]] cargo ...   the pass must come from that platform:
                               macos, windows, linux or a distribution's id; then aarch64,
                               x86_64 or any; then a version range, N (with its point
                               releases), N+ or N..M — on=macos, on=ubuntu-x86_64-24.04+
  children done                an umbrella: no task naming this one as parent is live —
                               a task nothing names as parent refuses
  all(<pred>, <pred>, ...)     every predicate must hold
Paths: no leading / or -, no .. segment. run cargo test must observe `ok. N passed`, N >= 1.
Anything not keyword-led is legacy shell: it runs only behind the per-clone approval gate.";

/// One line naming the grammar — for refusals at authoring time.
pub const GRAMMAR_LINE: &str = "exists|absent <path> · contains|lacks <path> <token|/regex/> · \
                                run [on=<platform>[-<arch>[-<range>]]] cargo test|build|fmt <args> \
                                [package=<crate> target=<name> manifest=<path>] \
                                · children done · all(p, p)";

/// The refusal for a keyword-led verify that does not parse — the same
/// words at `add`, `set`, `add --batch` and `start`, so a verify close
/// would refuse is never minted (mw-8e769q0).
#[must_use]
pub fn malformed_refusal(verify: &str, why: &str) -> String {
    format!(
        "verify `{verify}` is keyword-led but does not parse ({why}) — close would refuse it; \
         grammar: {GRAMMAR_LINE} (verify --help)"
    )
}

/// What a `verify:` string turned out to be.
pub enum Classified {
    /// Parsed predicates — safe by construction, no shell involved.
    Dsl(Vec<Predicate>),
    /// Keyword-led but invalid, with the reason: refuse loudly. Never
    /// run, never treated as shell.
    Malformed(String),
    /// Not DSL-shaped: legacy shell text for the MW-E5 trust gate.
    LegacyShell,
}

/// One declarative check.
pub enum Predicate {
    /// The repo-relative path names an existing file.
    Exists {
        /// Repo-relative path.
        path: String,
    },
    /// The repo-relative path names nothing.
    Absent {
        /// Repo-relative path.
        path: String,
    },
    /// The file's content matches the pattern.
    Contains {
        /// Repo-relative path.
        path: String,
        /// Literal token or raw regex.
        pattern: Pattern,
    },
    /// The file exists and its content does NOT match the pattern (MW-N3);
    /// a missing file refuses rather than passing.
    Lacks {
        /// Repo-relative path.
        path: String,
        /// Literal token or raw regex.
        pattern: Pattern,
    },
    /// A known tool with a class-checked argv.
    Run {
        /// Full argv, tool first, tokens as written — the executor spells
        /// `package=`/`target=` as `--package=`/`--test=` when it spawns.
        argv: Vec<String>,
        /// The platform the pass must come from (MW-E6); `None` is
        /// satisfied by every runner. Never part of the argv.
        on: Option<On>,
    },
    /// No task naming this one as its parent is live — the umbrella's
    /// check. The one predicate about the store and not a path; a task
    /// nothing names refuses rather than passing.
    ChildrenDone,
}

/// A `contains` pattern.
pub enum Pattern {
    /// Fixed-string match, single tight-class token.
    Literal(String),
    /// Regex source as written (between `/` delimiters). The parser has
    /// compiled it once, so the executor's compile cannot fail on it.
    Regex(String),
}

/// Per-tool argv grammars: tool → allowed first args (subcommands).
/// Everything after the subcommand is a tight-class arg.
const TOOLS: &[(&str, &[&str])] = &[("cargo", &["test", "build", "fmt"])];

/// The token that names where a `run`'s pass must come from.
const ON_PREFIX: &str = "on=";

const KEYWORDS: &[&str] = &["exists", "absent", "contains", "lacks", "run", "children"];

/// Dash-free spellings of the flags a scoped `cargo` run needs (MW-N1,
/// MW-N6): token prefix → the flag the executor writes. A typed flag
/// refuses naming its spelling (MW-N2).
pub const SCOPING_TOKENS: &[(&str, &str)] = &[
    ("package=", "--package"),
    ("target=", "--test"),
    (MANIFEST_PREFIX, "--manifest-path"),
];

/// The token that names the `Cargo.toml` a `run cargo` is for (MW-N6).
/// Its value is a path, so the executor confines it before it spawns.
pub const MANIFEST_PREFIX: &str = "manifest=";

/// Classify one `verify:` string. Parsing only — nothing here executes.
#[must_use]
pub fn classify(text: &str) -> Classified {
    let t = text.trim();
    if let Some(inner) = t.strip_prefix("all(") {
        let Some(inner) = inner.strip_suffix(')') else {
            return Classified::Malformed("all( without closing )".into());
        };
        let mut preds = Vec::new();
        for part in split_all(inner) {
            match predicate(part.trim()) {
                Ok(p) => preds.push(p),
                Err(e) => return Classified::Malformed(e),
            }
        }
        return Classified::Dsl(preds);
    }
    let first = t.split_whitespace().next().unwrap_or("");
    if !KEYWORDS.contains(&first) {
        return Classified::LegacyShell;
    }
    match predicate(t) {
        Ok(p) => Classified::Dsl(vec![p]),
        Err(e) => Classified::Malformed(e),
    }
}

/// The predicates inside `all(…)`: split on the commas outside a pattern,
/// so a regex keeps its own (`/x{2,3}/`, `/^a,b/`). A pattern opens at a
/// `/` that starts the third token of a `contains` or `lacks`, and ends at
/// the next `/` that a comma or the end of the list follows; a `\` takes
/// the character after it, so `\/` never ends one. A pattern left open
/// runs to the end and is refused as one predicate.
fn split_all(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut in_regex = false;
    let mut after_space = true;
    let mut chars = inner.char_indices();
    while let Some((i, c)) = chars.next() {
        if in_regex {
            if c == '\\' {
                chars.next();
            } else if c == '/' {
                let rest = inner[i + 1..].trim_start();
                in_regex = !(rest.is_empty() || rest.starts_with(','));
            }
        } else if c == ',' {
            parts.push(&inner[start..i]);
            start = i + 1;
        } else if c == '/' && after_space {
            let mut words = inner[start..i].split_whitespace();
            in_regex = matches!(words.next(), Some("contains" | "lacks")) && words.count() == 1;
        }
        after_space = c.is_whitespace();
    }
    parts.push(&inner[start..]);
    parts
}

fn predicate(p: &str) -> Result<Predicate, String> {
    let (kw, rest) = p.split_once(char::is_whitespace).unwrap_or((p, ""));
    let rest = rest.trim();
    match kw {
        "exists" => one_path(kw, rest, "_./-*")
            .and_then(|path| glob_path(&path))
            .map(|path| Predicate::Exists { path }),
        "absent" => one_path(kw, rest, "_./-").map(|path| Predicate::Absent { path }),
        "contains" | "lacks" => {
            let (path_tok, pat) = rest
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("{kw} needs <path> <literal|/regex/>"))?;
            let path = file_path_token(kw, path_tok)?;
            let pattern = pattern(pat.trim())?;
            Ok(if kw == "lacks" {
                Predicate::Lacks { path, pattern }
            } else {
                Predicate::Contains { path, pattern }
            })
        }
        "run" => run(rest),
        "children" if rest == "done" => Ok(Predicate::ChildrenDone),
        "children" => Err("children takes one word: `children done`".into()),
        "" => Err("empty predicate".into()),
        other => Err(format!("unknown predicate: {other}")),
    }
}

/// A path `exists` may glob: at most one `*`, inside the last segment,
/// beside at least one literal character (MW-N4 — one dated artifact,
/// never a directory walk). Plain paths pass through.
fn glob_path(path: &str) -> Result<String, String> {
    let stars = path.matches('*').count();
    if stars == 0 {
        return Ok(path.to_string());
    }
    let last = path.rsplit('/').next().unwrap_or(path);
    if stars > 1 || !last.contains('*') || last == "*" {
        return Err(format!(
            "exists takes one * inside the last path segment, beside literal text: {path}"
        ));
    }
    Ok(path.to_string())
}

/// A path `contains`/`lacks` reads: a file, never a directory — the
/// trailing slash that would ask for a walk refuses at parse (MW-N4).
fn file_path_token(kw: &str, t: &str) -> Result<String, String> {
    if t.ends_with('/') {
        return Err(format!("{kw} reads one file, never a directory: {t}"));
    }
    path_token(t)
}

fn one_path(kw: &str, rest: &str, class: &str) -> Result<String, String> {
    if rest.is_empty() {
        return Err(format!("{kw} needs a path"));
    }
    if rest.split_whitespace().nth(1).is_some() {
        return Err(format!("{kw} takes exactly one path"));
    }
    path_token_in(rest, class)
}

/// Repo-relative, dash-free, traversal-free, tight class.
fn path_token(t: &str) -> Result<String, String> {
    path_token_in(t, "_./-")
}

fn path_token_in(t: &str, class: &str) -> Result<String, String> {
    if !class_ok(t, class) {
        return Err(format!("bad path token: {t}"));
    }
    if t.starts_with('/') || t.starts_with('-') {
        return Err(format!("path must be repo-relative, dash-free: {t}"));
    }
    if t.split('/').any(|seg| seg == "..") {
        return Err(format!("path may not traverse up: {t}"));
    }
    Ok(t.to_string())
}

fn pattern(pat: &str) -> Result<Pattern, String> {
    if let Some(inner) = pat.strip_prefix('/') {
        let Some(inner) = inner.strip_suffix('/') else {
            return Err(format!("regex needs both / delimiters: {pat}"));
        };
        if inner.is_empty() {
            return Err("empty regex".into());
        }
        if let Err(e) = compile(inner) {
            return Err(format!(
                "regex /{inner}/ does not compile: {}",
                compile_reason(&e)
            ));
        }
        return Ok(Pattern::Regex(inner.to_string()));
    }
    if pat.starts_with('-') || !class_ok(pat, "_.:/=-") {
        return Err(format!("bad literal token: {pat} (use /regex/ for more)"));
    }
    Ok(Pattern::Literal(pat.to_string()))
}

/// The regex a `contains` or `lacks` pattern is: grep-like, `^` and `$`
/// anchoring lines. The parser and the executor both compile through
/// here, so a pattern that parses is one the executor can match with.
///
/// # Errors
/// The regex crate's, when the pattern does not compile.
pub fn compile(re: &str) -> Result<regex::Regex, regex::Error> {
    regex::RegexBuilder::new(re).multi_line(true).build()
}

/// Why a pattern does not compile, in one line: the regex crate draws the
/// pattern with a caret under the fault and gives its reason last.
fn compile_reason(e: &regex::Error) -> String {
    let text = e.to_string();
    let last = text.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("");
    last.trim().trim_start_matches("error: ").to_string()
}

/// A `run`: an optional `on=` token, then the tool's argv. Per-tool
/// grammar: known tool, known subcommand, tight-class args with no
/// leading dash — flags are the injection surface, so no flags. `on=` is
/// read here and kept out of the argv; anywhere but between `run` and the
/// tool it refuses, since cargo would take it for a filter that matches
/// nothing.
fn run(rest: &str) -> Result<Predicate, String> {
    let mut toks = rest.split_whitespace().peekable();
    let on = match toks.peek().and_then(|t| t.strip_prefix(ON_PREFIX)) {
        Some(text) => {
            toks.next();
            Some(On::parse(text)?)
        }
        None => None,
    };
    let tool = toks.next().ok_or("run needs <tool> <subcommand> …")?;
    if tool.starts_with(ON_PREFIX) {
        return Err("a run takes one on= — all(…) over two runs asks for a pass from each".into());
    }
    let subs = TOOLS
        .iter()
        .find(|(t, _)| *t == tool)
        .map(|(_, subs)| *subs)
        .ok_or_else(|| format!("unknown tool: {tool}"))?;
    let sub = toks
        .next()
        .ok_or_else(|| format!("{tool} needs a subcommand"))?;
    if !subs.contains(&sub) {
        return Err(format!(
            "{tool} {sub} is not in the grammar: {tool} takes {}",
            subs.join(", ")
        ));
    }
    let mut argv = vec![tool.to_string(), sub.to_string()];
    for arg in toks {
        if arg.starts_with('-') {
            return Err(dash_refusal(arg));
        }
        if arg.starts_with(ON_PREFIX) {
            return Err(format!(
                "{arg} sits between run and the tool: run {arg} {tool} {sub} …"
            ));
        }
        if !class_ok(arg, "_.:/=-") {
            return Err(format!("bad arg token: {arg}"));
        }
        scoping_token_ok(sub, arg)?;
        let again = |a: &String| a.starts_with(MANIFEST_PREFIX);
        if arg.starts_with(MANIFEST_PREFIX) && argv.iter().any(again) {
            return Err(format!(
                "a run takes one {MANIFEST_PREFIX} — {tool} reads one manifest"
            ));
        }
        argv.push(arg.to_string());
    }
    Ok(Predicate::Run { argv, on })
}

/// A dash-led arg refuses (flags are the injection surface); the refusal
/// names the dash-free spelling where one exists (MW-N2).
fn dash_refusal(arg: &str) -> String {
    let spelled = match arg.split('=').next().unwrap_or(arg) {
        "-p" | "--package" => Some("package=<crate>"),
        "--test" => Some("target=<name>"),
        "--manifest-path" => Some("manifest=<path>"),
        _ => None,
    };
    match spelled {
        Some(s) => format!("bad arg token: {arg} — args carry no leading dash; spell it {s}"),
        None => format!("bad arg token: {arg} — args carry no leading dash"),
    }
}

/// `package=<crate>` is legal on `test` and `build`, `target=<name>` on
/// `test`; each value is one crate-or-target name (letters, digits, `_`,
/// `-`), never empty, never dash-led, never another `=` (MW-N1).
/// `manifest=<path>` is legal on every subcommand, and its value is a
/// path (MW-N6).
fn scoping_token_ok(sub: &str, arg: &str) -> Result<(), String> {
    for (prefix, flag) in SCOPING_TOKENS {
        let Some(value) = arg.strip_prefix(prefix) else {
            continue;
        };
        let allowed = match *flag {
            "--package" => matches!(sub, "test" | "build"),
            "--test" => sub == "test",
            _ => return manifest_ok(value),
        };
        if !allowed {
            return Err(format!("{prefix}<name> is not a cargo {sub} token"));
        }
        if value.starts_with('-') {
            return Err(format!(
                "bad {prefix} value: {value:?} — a crate or target name carries no leading dash"
            ));
        }
        if !class_ok(value, "_-") {
            return Err(format!(
                "bad {prefix} value: {value:?} — one crate or target name (letters, digits, _ -)"
            ));
        }
    }
    Ok(())
}

/// A `manifest=` value: a repo-relative path, held to the class every DSL
/// path is, to a file named `Cargo.toml`. Cargo reads the flag's value as
/// a path and nothing else, and a value that leads with a dash is refused
/// all the same, as every scoping value is. A crate inside the store is
/// refused too: a branch that touches the store alone is trusted because
/// nothing there is built ([`crate::provenance`]).
fn manifest_ok(value: &str) -> Result<(), String> {
    if value.starts_with('-') {
        return Err(format!(
            "bad {MANIFEST_PREFIX} value: {value:?} — a path carries no leading dash"
        ));
    }
    if value.rsplit('/').next() != Some("Cargo.toml") {
        return Err(format!(
            "{MANIFEST_PREFIX} names a Cargo.toml of the repo: {value:?}"
        ));
    }
    path_token(value)?;
    if names_the_store(value) {
        return Err(crate::provenance::manifest_in_store(value));
    }
    Ok(())
}

/// Does a repo-relative path lead into the store, as text? It is read as
/// a filesystem may read it: empty and `.` steps dropped, ASCII case
/// folded. The executor asks the filesystem itself before it spawns.
fn names_the_store(path: &str) -> bool {
    let steps = || {
        path.split('/')
            .filter(|step| !step.is_empty() && *step != ".")
    };
    let store = crate::provenance::STORE_PREFIX
        .split('/')
        .filter(|step| !step.is_empty());
    store.clone().count() < steps().count()
        && store
            .zip(steps())
            .all(|(ours, theirs)| ours.eq_ignore_ascii_case(theirs))
}

/// ASCII-alphanumeric plus `extra`, non-empty.
fn class_ok(t: &str, extra: &str) -> bool {
    !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

impl std::fmt::Display for Predicate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Predicate::Exists { path } => write!(f, "exists {path}"),
            Predicate::Absent { path } => write!(f, "absent {path}"),
            Predicate::Contains { path, pattern } => write!(f, "contains {path} {pattern}"),
            Predicate::Lacks { path, pattern } => write!(f, "lacks {path} {pattern}"),
            Predicate::Run { argv, on: None } => write!(f, "run {}", argv.join(" ")),
            Predicate::Run { argv, on: Some(on) } => {
                write!(f, "run {ON_PREFIX}{on} {}", argv.join(" "))
            }
            Predicate::ChildrenDone => write!(f, "children done"),
        }
    }
}

impl std::fmt::Display for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Pattern::Literal(l) => write!(f, "{l}"),
            Pattern::Regex(r) => write!(f, "/{r}/"),
        }
    }
}
