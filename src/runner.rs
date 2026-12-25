//! Runners (DESIGN §12b Runners, MW-E7): the places a `run` may execute.
//! The clone names them in `docs/meshwork/.cache/runners.toml`, beside the
//! approvals and for their reason: a merged file must never choose where
//! the tree is sent. The machine the binary is on is a runner too, named
//! `here`: it is described
//! from the build target and the system's version file, with no process
//! spawned, and it is tried last. Nothing in this module spawns a runner.
//! It says what the clone has and which runner a `run` goes to, and it
//! asks git one thing first: a file that git tracks came by a commit, is
//! not the clone's, and is refused ([`foreign`]).

use crate::verify_on::{Arch, On, Version};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The name of the machine the binary is on; no runner in the file takes it.
pub const HERE: &str = "here";

/// The one variable that narrows a `run`'s route to a single runner.
pub const ONLY_ENV: &str = "MESHWORK_RUNNER";

/// What a runner is, in the spelling `on=` takes with every part present:
/// `ubuntu-x86_64-24.04`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// `macos`, `windows`, or a Linux distribution's id (`linux` where the
    /// machine names none).
    pub platform: String,
    /// `aarch64`, `x86_64`, or what the build target calls another.
    pub arch: String,
    /// The version as its text and its numbers; absent only where the
    /// machine cannot be asked for one without a process.
    pub version: Option<(String, Version)>,
}

impl Description {
    /// Read `<platform>-<arch>-<version>`, every part present — what a
    /// runner prints when it is asked to describe itself.
    ///
    /// # Errors
    /// Text that is not that spelling.
    pub fn parse(text: &str) -> Result<Self, String> {
        let shape = || format!("{text:?} is not <platform>-<arch>-<version>");
        let segments: Vec<&str> = text.split('-').collect();
        let at = segments
            .iter()
            .position(|s| Arch::parse(s).is_some())
            .ok_or_else(shape)?;
        let [version] = &segments[at + 1..] else {
            return Err(shape());
        };
        Self::of(&segments[..at].join("-"), segments[at], version).map_err(|_| shape())
    }

    /// A description from its three parts, each held to its class.
    ///
    /// # Errors
    /// The part that is outside its class, by name.
    pub fn of(platform: &str, arch: &str, version: &str) -> Result<Self, String> {
        if !platform_ok(platform) {
            return Err(format!(
                "platform {platform:?} is not macos, windows or a distribution's id"
            ));
        }
        if Arch::parse(arch).is_none() {
            return Err(format!("arch {arch:?} is not aarch64 or x86_64"));
        }
        let numbers = Version::parse(version)
            .ok_or_else(|| format!("version {version:?} is not dotted numbers"))?;
        Ok(Self {
            platform: platform.to_string(),
            arch: arch.to_string(),
            version: Some((version.to_string(), numbers)),
        })
    }

    /// Does this runner satisfy what a `run` asks? A `run` that asks for
    /// nothing is satisfied by every runner.
    #[must_use]
    pub fn satisfies(&self, on: Option<&On>) -> bool {
        let Some(on) = on else {
            return true;
        };
        let platform = on.platform == self.platform
            || (on.platform == "linux" && !matches!(self.platform.as_str(), "macos" | "windows"));
        let arch = on.arch.is_none_or(|arch| arch.as_str() == self.arch);
        let version = match (&on.range, &self.version) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(range), Some((_, version))) => range.takes(version),
        };
        platform && arch && version
    }
}

impl std::fmt::Display for Description {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.platform, self.arch)?;
        match &self.version {
            Some((text, _)) => write!(f, "-{text}"),
            None => Ok(()),
        }
    }
}

/// A platform a runner may be: lowercase letters, digits, `_ . -`, led by
/// a letter in every dash-separated part, and no arch word among them.
fn platform_ok(platform: &str) -> bool {
    !platform.is_empty()
        && platform.split('-').all(|part| {
            part.starts_with(|c: char| c.is_ascii_lowercase())
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.".contains(c))
                && Arch::parse(part).is_none()
                && part != "any"
        })
}

/// One place a `run` may execute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    /// What the clone calls it; `here` is the machine.
    pub name: String,
    /// What it is.
    pub description: Description,
    /// The argv that reaches it, which `describe` or `run <argv…>` is
    /// appended to. Empty for `here`, which is reached by no command.
    pub command: Vec<String>,
    /// Its own wall clock for one `run`; the executor's stands in.
    pub timeout: Option<Duration>,
}

impl Runner {
    /// Is this the machine the binary is on?
    #[must_use]
    pub fn is_here(&self) -> bool {
        self.name == HERE
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    runner: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    platform: String,
    arch: String,
    version: String,
    command: Vec<String>,
    timeout: Option<u64>,
}

/// The clone's file, repo-relative, as every message names it.
pub const FILE: &str = "docs/meshwork/.cache/runners.toml";

/// Where the clone names its runners.
#[must_use]
pub fn file_path(root: &Path) -> PathBuf {
    root.join(FILE)
}

/// Why the file under `root` is not the clone's own, when it is not: git
/// tracks it, or could not say. `None` for the clone's own file and where
/// there is none.
#[must_use]
pub fn foreign(root: &Path) -> Option<String> {
    crate::provenance::clone_own(root, FILE).err()
}

/// The runners a file names, in its order. Every entry is read or none
/// is: a runner that was skipped would be a build on the machine that
/// nobody asked for.
///
/// # Errors
/// Text that is not TOML, a key the format does not have, a missing one,
/// a part outside its class, an empty command, a name used twice, or the
/// name `here`.
pub fn parse_file(text: &str) -> Result<Vec<Runner>, String> {
    // The parser's whole report: it quotes the line, which is what names
    // the key when a value is the wrong type.
    let file: File = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    let mut runners: Vec<Runner> = Vec::new();
    for entry in file.runner {
        let name = entry.name;
        let named = |why: String| format!("runner {name:?}: {why}");
        let in_class = |c: char| c.is_ascii_alphanumeric() || "_.-".contains(c);
        if name.is_empty() || !name.chars().all(in_class) {
            return Err(named("a name is letters, digits, _ . -".into()));
        }
        if name == HERE {
            return Err(named("that name is the machine's own".into()));
        }
        if runners.iter().any(|r| r.name == name) {
            return Err(named("the name is used twice".into()));
        }
        let description =
            Description::of(&entry.platform, &entry.arch, &entry.version).map_err(&named)?;
        if entry.command.first().is_none_or(String::is_empty) {
            return Err(named("command needs a program to start".into()));
        }
        if entry.timeout == Some(0) {
            return Err(named("timeout is whole seconds, one or more".into()));
        }
        runners.push(Runner {
            name,
            description,
            command: entry.command,
            timeout: entry.timeout.map(Duration::from_secs),
        });
    }
    Ok(runners)
}

/// Every runner of this clone, in the order a `run` tries them: the
/// file's, then `here`. No file is no runner but `here`.
///
/// # Errors
/// A file that is there and is not the clone's own, or cannot be read
/// whole — refused, never skipped, with the file's path.
pub fn load(root: &Path) -> Result<Vec<Runner>, String> {
    if let Some(why) = foreign(root) {
        return Err(format!("{FILE} is not read, and no run is routed: {why}"));
    }
    let path = file_path(root);
    let refused = |why: String| {
        format!("{FILE} does not read, and no run is routed until it is mended \u{2014} {why}")
    };
    let mut runners = match std::fs::read_to_string(&path) {
        Ok(text) => parse_file(&text).map_err(refused)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(refused(e.to_string())),
    };
    runners.push(here());
    Ok(runners)
}

/// The machine the binary is on, described with no process spawned:
/// platform and arch from the build target, the version from the
/// system's own file.
#[must_use]
pub fn here() -> Runner {
    let read = |path: &str| std::fs::read_to_string(path).ok();
    let (platform, version) = match std::env::consts::OS {
        "macos" => (
            "macos".to_string(),
            read("/System/Library/CoreServices/SystemVersion.plist")
                .and_then(|plist| product_version(&plist)),
        ),
        "linux" => {
            let text = read("/etc/os-release").or_else(|| read("/usr/lib/os-release"));
            let (id, version) = text.as_deref().map(os_release).unwrap_or_default();
            (id.unwrap_or_else(|| "linux".to_string()), version)
        }
        other => (other.to_string(), None),
    };
    let version = version.and_then(|text| Version::parse(&text).map(|numbers| (text, numbers)));
    Runner {
        name: HERE.to_string(),
        description: Description {
            platform,
            arch: std::env::consts::ARCH.to_string(),
            version,
        },
        command: Vec::new(),
        timeout: None,
    }
}

/// `ID` and `VERSION_ID` of an `os-release` file. An id outside the
/// platform class is no id.
#[must_use]
pub fn os_release(text: &str) -> (Option<String>, Option<String>) {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let rest = line.trim().strip_prefix(key)?.strip_prefix('=')?;
            let rest = rest.trim();
            let bare = rest
                .strip_prefix('"')
                .and_then(|r| r.strip_suffix('"'))
                .or_else(|| rest.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')))
                .unwrap_or(rest);
            Some(bare.to_string())
        })
    };
    (
        value("ID").filter(|id| platform_ok(id) && id != "macos" && id != "windows"),
        value("VERSION_ID"),
    )
}

/// `ProductVersion` of macOS's `SystemVersion.plist`.
#[must_use]
pub fn product_version(plist: &str) -> Option<String> {
    let after = plist.split_once("<key>ProductVersion</key>")?.1;
    let value = after.split_once("<string>")?.1.split_once("</string>")?.0;
    Some(value.trim().to_string())
}

/// Every runner a `run` may go to, in the order they are tried: each one
/// whose description satisfies it, the machine last. `only` narrows them
/// to the runner of that name, which must still satisfy.
///
/// # Errors
/// As [`choose`]: none satisfies, or `only` names a runner the clone
/// lacks.
pub fn candidates<'a>(
    runners: &'a [Runner],
    on: Option<&On>,
    only: Option<&str>,
) -> Result<Vec<&'a Runner>, String> {
    let first = choose(runners, on, only)?;
    if only.is_some() {
        return Ok(vec![first]);
    }
    Ok(runners
        .iter()
        .filter(|r| r.description.satisfies(on))
        .collect())
}

/// The first runner a `run` is offered to: the first, in order, whose
/// description satisfies it. `only` narrows the choice to the runner of
/// that name, which must still satisfy.
///
/// # Errors
/// No runner satisfies — the need and every runner the clone has, each
/// with its description; or `only` names a runner the clone lacks.
pub fn choose<'a>(
    runners: &'a [Runner],
    on: Option<&On>,
    only: Option<&str>,
) -> Result<&'a Runner, String> {
    let has = || {
        runners
            .iter()
            .map(|r| format!("{} ({})", r.name, r.description))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let need = || on.map_or_else(|| "a run".to_string(), |on| format!("on={on}"));
    match only {
        Some(name) => {
            let runner = runners.iter().find(|r| r.name == name).ok_or_else(|| {
                format!(
                    "{ONLY_ENV}={name} names no runner of this clone — it has {}",
                    has()
                )
            })?;
            if runner.description.satisfies(on) {
                Ok(runner)
            } else {
                Err(format!(
                    "{ONLY_ENV}={name} is {}, which does not satisfy {} — this clone has {}",
                    runner.description,
                    need(),
                    has()
                ))
            }
        }
        None => runners
            .iter()
            .find(|r| r.description.satisfies(on))
            .ok_or_else(|| {
                format!(
                    "no runner of this clone satisfies {} — it has {}",
                    need(),
                    has()
                )
            }),
    }
}
