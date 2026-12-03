//! Store discovery and loading (DESIGN §1, §3): a repo's `meshwork/` layout
//! read into memory — config plus every task file parsed (never skipped;
//! failures ride along as [`ParsedTask::Invalid`], MW-I2).

use crate::parse::{parse_task_file, ParsedTask};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Errors loading a store. Parse failures are NOT here — they're data
/// (invalid rows), not errors.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// The directory has no `docs/meshwork/config.toml`.
    #[error("not a meshwork store: {0} (missing docs/meshwork/config.toml — run `meshwork init`)")]
    NotAStore(PathBuf),
    /// Filesystem failure walking the store.
    #[error("reading store: {0}")]
    Io(#[from] std::io::Error),
    /// `config.toml` exists but does not parse.
    #[error("bad config {path}: {message}")]
    BadConfig {
        /// Path to the offending config.toml.
        path: PathBuf,
        /// TOML parse error text.
        message: String,
    },
}

/// The store format this binary understands (mw-n6nvzpa). The minting-rule
/// idiom (§15.8) covers additive change; bump this only on a SEMANTIC
/// format change, so old binaries refuse loudly instead of misreading.
/// Format 2 (mw-bvxpeef): `archive/bundle-NNNN.md` holds many task
/// documents — a format-1 reader would take a bundle for one task.
pub const STORE_FORMAT: u64 = 2;

/// `docs/meshwork/.gitattributes` — the committed union attribute is the
/// store's whole concurrency mechanism (FORMAT.md Merge semantics). `init`
/// writes it, lint errors when a line is missing, `lint --fix` restores it
/// (mw-mtn4hp8).
pub const GITATTRIBUTES: &str = "/*.md merge=union\n/archive/*.md merge=union\n";

/// `docs/meshwork/config.toml` (DESIGN §1). Unknown keys are ignored by serde —
/// config is not the strict surface task files are.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// Repo alias used as the ID prefix (`az` → `az-k7f3`).
    pub alias: String,
    /// Store format version; absent = 1 (every pre-marker store).
    #[serde(default)]
    pub format: Option<u64>,
    /// Fallback comment author (MW-K1 chain: `--as` → env → this → error).
    #[serde(default)]
    pub default_author: Option<String>,
    /// Cosmetic category-depth names (MW-B8); zero semantics.
    #[serde(default)]
    pub hierarchy: Option<Hierarchy>,
    /// Mirror opt-in (MW-H1): `mirror = true`, or a `[mirror]` table with
    /// knobs (mw-pvfrpd4). Absent = off.
    #[serde(default)]
    pub mirror: Option<MirrorConfig>,
    /// `[stats]` — the derived projection's one parameter (MW-S5).
    #[serde(default)]
    pub stats: Option<StatsConfig>,
    /// `[decay]` — how long ready work may sit before lint asks about it.
    #[serde(default)]
    pub decay: Option<DecayConfig>,
    /// `[session]` — what the plugin's hooks act on in a session, held as
    /// the table TOML read. [`load_config`] refuses a line that is no count
    /// of tokens; a key nothing reads is lint's to name.
    #[serde(default)]
    pub session: Option<toml::Table>,
    /// The tables other than `[session]` that hold the handoff key, each by
    /// its dotted path, the file's top level as the empty path. A line
    /// written there is in force nowhere; [`load_config`] finds them for
    /// lint.
    #[serde(skip)]
    pub stray_handoff_lines: Vec<String>,
}

/// The one key `[session]` holds: the context size, in tokens, above which
/// the plugin's boundary hook tells a session to hand off.
pub const HANDOFF_ABOVE_TOKENS: &str = "handoff_above_tokens";

/// The table the handoff key belongs under.
const SESSION_TABLE: &str = "session";

/// `[stats]` table (FORMAT.md §config.toml).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct StatsConfig {
    /// Width of every `_w` window in days; absent = 7.
    #[serde(default)]
    pub window_days: Option<i64>,
}

/// `[decay]` table (FORMAT.md §config.toml).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DecayConfig {
    /// The triage age in days; absent = 14.
    #[serde(default)]
    pub triage_days: Option<i64>,
}

impl Config {
    /// `[stats] window_days`, or the default.
    #[must_use]
    pub fn window_days(&self) -> i64 {
        self.stats
            .as_ref()
            .and_then(|s| s.window_days)
            .unwrap_or(crate::views::DEFAULT_WINDOW_DAYS)
    }

    /// `[decay] triage_days`, or the default. A value under one day is no
    /// age at all and reads as the default.
    #[must_use]
    pub fn triage_days(&self) -> i64 {
        self.decay
            .as_ref()
            .and_then(|d| d.triage_days)
            .filter(|days| *days >= 1)
            .unwrap_or(crate::facts::TRIAGE_DAYS)
    }

    /// `[session] handoff_above_tokens`, or `None` when the store names no
    /// line: the hook that acts on it has a line of its own for that. A
    /// loaded config never holds a value that is not a count.
    #[must_use]
    pub fn handoff_above_tokens(&self) -> Option<i64> {
        match self.session.as_ref()?.get(HANDOFF_ABOVE_TOKENS)? {
            toml::Value::Integer(tokens) if *tokens >= 1 => Some(*tokens),
            _ => None,
        }
    }

    /// The keys under `[session]` that nothing reads, in the table's order.
    #[must_use]
    pub fn unread_session_keys(&self) -> Vec<&str> {
        self.session
            .iter()
            .flat_map(|table| table.keys())
            .map(String::as_str)
            .filter(|key| *key != HANDOFF_ABOVE_TOKENS)
            .collect()
    }

    /// True when the config shows a handoff line was written and none is in
    /// force: `[session]` names no line, and either holds a key nothing
    /// reads or the key sits under another table. Such a store is not one
    /// that names no line, and whatever acts on the line is told so.
    #[must_use]
    pub fn handoff_line_misplaced(&self) -> bool {
        self.handoff_above_tokens().is_none()
            && (!self.unread_session_keys().is_empty() || !self.stray_handoff_lines.is_empty())
    }
}

/// Why a `[session]` table cannot be acted on, if it cannot: its line is
/// there and is not a whole number of tokens, 1 or more. A setting that
/// reads as no setting would leave a session running past a line its owner
/// drew, so the store does not load with one.
fn session_refusal(config: &Config) -> Option<String> {
    let line = config.session.as_ref()?.get(HANDOFF_ABOVE_TOKENS)?;
    if matches!(line, toml::Value::Integer(tokens) if *tokens >= 1) {
        return None;
    }
    Some(format!(
        "`[session] {HANDOFF_ABOVE_TOKENS}` is {line}; it is a whole number of tokens, 1 or more"
    ))
}

/// Every table but `[session]` that holds the handoff key, by dotted path:
/// the table's name misspelled, or the header left out. Arrays of tables
/// are walked too, so no nesting hides one.
fn stray_handoff_lines(config: &toml::Table) -> Vec<String> {
    fn walk(table: &toml::Table, path: &mut Vec<String>, found: &mut Vec<String>) {
        if table.contains_key(HANDOFF_ABOVE_TOKENS) && path.as_slice() != [SESSION_TABLE] {
            found.push(path.join("."));
        }
        for (key, value) in table {
            let inner: Vec<&toml::Table> = match value {
                toml::Value::Table(inner) => vec![inner],
                toml::Value::Array(items) => {
                    items.iter().filter_map(toml::Value::as_table).collect()
                }
                _ => continue,
            };
            path.push(key.clone());
            for table in inner {
                walk(table, path, found);
            }
            path.pop();
        }
    }
    let mut found = Vec::new();
    walk(config, &mut Vec::new(), &mut found);
    found.dedup();
    found
}

/// `mirror = <bool>` or `[mirror]` — both spellings legal.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum MirrorConfig {
    /// Plain opt-in flag.
    Flag(bool),
    /// Table form with knobs.
    Table(MirrorTable),
}

/// `[mirror]` knobs.
#[derive(Debug, Clone, Deserialize)]
pub struct MirrorTable {
    /// Opt-in; absent = the table's presence opts in.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// Loud escape hatch for the default-branch guard (mw-pvfrpd4):
    /// pushing from a non-default branch publishes unretractable state.
    #[serde(default)]
    pub allow_non_default: bool,
}

impl Config {
    /// mw-pvfrpd4's escape hatch — table form only, false everywhere else.
    #[must_use]
    pub fn mirror_allow_non_default(&self) -> bool {
        matches!(&self.mirror, Some(MirrorConfig::Table(t)) if t.allow_non_default)
    }
}

/// `[hierarchy]` table — display names only (MW-B8).
#[derive(Debug, Clone, Deserialize)]
pub struct Hierarchy {
    /// Display names for category depths, outermost first.
    #[serde(default)]
    pub levels: Vec<String>,
}

/// One task file: name + parse outcome, in filename order.
#[derive(Debug, Clone)]
pub struct TaskEntry {
    /// File name within `docs/meshwork/`.
    pub file_name: String,
    /// Parse outcome (valid task or loud invalid).
    pub parsed: ParsedTask,
}

/// A loaded repo store.
#[derive(Debug, Clone)]
pub struct RepoStore {
    /// Registry name; defaults to the repo directory's name (DESIGN §4 gid
    /// prefix — the portfolio registry uses the same default, MW-G2).
    pub repo: String,
    /// Repo root (the directory containing `meshwork/`).
    pub root: PathBuf,
    /// Parsed config.
    pub config: Config,
    /// Every `tasks/*.md`, filename-sorted.
    pub entries: Vec<TaskEntry>,
}

impl RepoStore {
    /// Global ID (`repo#id`) for a task ID in this store.
    #[must_use]
    pub fn gid(&self, id: &str) -> String {
        format!("{}#{id}", self.repo)
    }
}

/// Task files live in the store dir itself — `docs/meshwork/`, flat
/// (mw-acgp). Shared so verbs never re-derive the layout.
#[must_use]
pub fn tasks_dir(root: &Path) -> PathBuf {
    root.join("docs").join("meshwork")
}

/// Where terminal (done/dropped) task files live (mw-45e2qf4). Archived
/// tasks stay fully loaded and queryable — only the clutter moves.
pub const ARCHIVE_SUBDIR: &str = "archive";

/// Move a task file into (`terminal`) or out of (live) the archive,
/// returning its new path; a file already in the right place is untouched.
///
/// # Errors
/// I/O failures creating the target dir or renaming.
pub fn relocate_for_status(path: &Path, terminal: bool) -> std::io::Result<PathBuf> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("task file has no parent dir"))?;
    let in_archive = parent.file_name().is_some_and(|n| n == ARCHIVE_SUBDIR);
    if terminal == in_archive {
        return Ok(path.to_path_buf());
    }
    let file_name = path
        .file_name()
        .ok_or_else(|| std::io::Error::other("task file has no file name"))?
        .to_owned();
    let target_dir = if terminal {
        parent.join(ARCHIVE_SUBDIR)
    } else {
        parent
            .parent()
            .ok_or_else(|| std::io::Error::other("archive dir has no parent"))?
            .to_path_buf()
    };
    std::fs::create_dir_all(&target_dir)?;
    let target = target_dir.join(file_name);
    std::fs::rename(path, &target)?;
    Ok(target)
}

/// Load just the config of a store.
///
/// # Errors
/// [`StoreError::NotAStore`] when `docs/meshwork/config.toml` is missing,
/// [`StoreError::BadConfig`] when it doesn't parse.
pub fn load_config(root: &Path) -> Result<Config, StoreError> {
    let config_path = root.join("docs").join("meshwork").join("config.toml");
    let config_text = match std::fs::read_to_string(&config_path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(StoreError::NotAStore(root.to_path_buf()))
        }
        Err(e) => return Err(e.into()),
    };
    let mut config: Config = toml::from_str(&config_text).map_err(|e| StoreError::BadConfig {
        path: config_path.clone(),
        message: e.to_string(),
    })?;
    // Text that parsed as a `Config` is TOML; the second read is of the
    // whole table, where a key the typed read dropped can still be found.
    if let Ok(table) = config_text.parse::<toml::Table>() {
        config.stray_handoff_lines = stray_handoff_lines(&table);
    }
    // Refuse a store from the future, loudly — misreading a newer format
    // silently is the one unrecoverable failure mode (mw-n6nvzpa).
    let format = config.format.unwrap_or(1);
    if format > STORE_FORMAT {
        return Err(StoreError::BadConfig {
            path: config_path,
            message: format!(
                "store format {format} is newer than this binary understands \
                 (max {STORE_FORMAT}) — upgrade meshwork"
            ),
        });
    }
    if let Some(message) = session_refusal(&config) {
        return Err(StoreError::BadConfig {
            path: config_path,
            message,
        });
    }
    Ok(config)
}

/// Load a repo's store from its root directory.
///
/// # Errors
/// [`StoreError::NotAStore`] when `docs/meshwork/config.toml` is missing,
/// [`StoreError::BadConfig`] when it doesn't parse, or I/O failures walking
/// `docs/meshwork/`. Task-file parse failures never error — they load as
/// invalid entries (MW-I2).
pub fn load_repo(root: &Path) -> Result<RepoStore, StoreError> {
    let config = load_config(root)?;
    let repo = repo_name(root);
    let tasks_dir = root.join("docs").join("meshwork");
    let mut entries = Vec::new();
    // Root + archive/ every invocation (mw-45e2qf4): archived tasks stay in
    // every table so needs-resolution and history are location-blind.
    for (dir, prefix) in [
        (tasks_dir.clone(), ""),
        (tasks_dir.join(ARCHIVE_SUBDIR), "archive/"),
    ] {
        match std::fs::read_dir(&dir) {
            Ok(dir) => {
                for entry in dir {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let is_md = entry
                        .path()
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
                    if !is_md {
                        continue;
                    }
                    let file_name = format!("{prefix}{name}");
                    // A bundle (format 2) is many documents under one
                    // name; each loads as its own entry, in bundle order.
                    if !prefix.is_empty() && crate::archive::is_bundle_name(&name) {
                        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
                        for parsed in crate::archive::load_bundle(&file_name, &text) {
                            entries.push(TaskEntry {
                                parsed,
                                file_name: file_name.clone(),
                            });
                        }
                        continue;
                    }
                    entries.push(TaskEntry {
                        parsed: parse_task_file(&entry.path()),
                        file_name,
                    });
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {} // fresh store
            Err(e) => return Err(e.into()),
        }
    }
    entries.sort_by(|a, b| a.file_name.cmp(&b.file_name));

    Ok(RepoStore {
        repo,
        root: root.to_path_buf(),
        config,
        entries,
    })
}

/// Walk up from `start` to the directory containing `.git` (dir, or the
/// file a linked worktree uses).
#[must_use]
pub fn find_git_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Locate the file holding a task by ID: `<id>.md` or the `<id>-<slug>.md`
/// glob — the ID prefix exists precisely for this lookup (DESIGN §2/§5) —
/// else the archive bundle whose documents include it. An existence
/// answer; a verb that reads or writes the task goes through
/// `archive::locate`, which knows which of the two it got.
#[must_use]
pub fn find_task_file(tasks_dir: &Path, id: &str) -> Option<PathBuf> {
    find_single(tasks_dir, id)
        .or_else(|| crate::archive::bundle_holding(&tasks_dir.join(ARCHIVE_SUBDIR), id))
}

/// A task's own file, root or archive; never a bundle.
#[must_use]
pub fn find_single(tasks_dir: &Path, id: &str) -> Option<PathBuf> {
    find_in_dir(tasks_dir, id).or_else(|| find_in_dir(&tasks_dir.join(ARCHIVE_SUBDIR), id))
}

fn find_in_dir(dir: &Path, id: &str) -> Option<PathBuf> {
    let exact = format!("{id}.md");
    let prefix = format!("{id}-");
    let mut hits: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n == exact || (n.starts_with(&prefix) && n.ends_with(".md"))
            })
        })
        .collect();
    hits.sort();
    hits.into_iter().next()
}

/// Registry name for a repo root: its directory name (canonicalized so `.`
/// works), falling back to `repo`.
fn repo_name(root: &Path) -> String {
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    canonical
        .file_name()
        .map_or_else(|| "repo".to_string(), |n| n.to_string_lossy().into_owned())
}
