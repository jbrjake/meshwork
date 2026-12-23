//! The `on=` token of a `run` (DESIGN §12b Runners, MW-E6): the platform
//! a pass must come from, `on=<platform>[-<arch>[-<range>]]`. Parsing
//! only — nothing here reads the machine or chooses where a `run` goes.
//!
//! ```text
//! platform := "macos" | "windows" | "linux" | a distribution's os-release id
//! arch     := "aarch64" | "x86_64" | "any"
//! range    := N | N "+" | N ".." M        (N, M dotted decimals)
//! ```
//! A distribution's id may itself carry a dash (`opensuse-leap`), so the
//! arch word is what ends the platform: the arch set is closed, and a
//! platform segment never leads with a digit. A range carries no `<` or
//! `>`, so the text keeps the rule that a shell metacharacter fails a
//! class.

/// An architecture a `run` asks for or a runner is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    /// 64-bit ARM.
    Aarch64,
    /// 64-bit x86.
    X86_64,
}

impl Arch {
    /// The one spelling the grammar takes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Aarch64 => "aarch64",
            Self::X86_64 => "x86_64",
        }
    }

    /// The architecture a word names, if it is one of the two.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [Self::Aarch64, Self::X86_64]
            .into_iter()
            .find(|arch| arch.as_str() == word)
    }
}

/// The word that asks for no architecture in particular.
const ANY_ARCH: &str = "any";

/// What other tools call the two architectures, and the spelling to use.
const ARCH_ALIASES: &[(&str, Arch)] = &[
    ("arm64", Arch::Aarch64),
    ("amd64", Arch::X86_64),
    ("x64", Arch::X86_64),
];

/// A version as dotted decimals, most significant first: `24.04` is
/// `[24, 4]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version(pub Vec<u32>);

impl Version {
    /// Dotted decimals and nothing else: no sign, no suffix, no empty
    /// component.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        text.split('.')
            .map(|part| {
                let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
                digits.then(|| part.parse::<u32>().ok()).flatten()
            })
            .collect::<Option<Vec<u32>>>()
            .map(Self)
    }

    /// Component by component, a missing component read as zero.
    #[must_use]
    pub fn order(&self, other: &Self) -> std::cmp::Ordering {
        let len = self.0.len().max(other.0.len());
        let at = |v: &Self, i: usize| v.0.get(i).copied().unwrap_or(0);
        (0..len)
            .map(|i| at(self, i).cmp(&at(other, i)))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    }

    /// Is `other` this version or one of its point releases? `24` leads
    /// `24.04`, and `24.04` leads `24.04.1`.
    #[must_use]
    pub fn leads(&self, other: &Self) -> bool {
        self.0
            .iter()
            .enumerate()
            .all(|(i, part)| other.0.get(i).copied().unwrap_or(0) == *part)
    }
}

/// The versions a `run` takes a pass from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Range {
    /// `N`: that version and its point releases.
    Line(Version),
    /// `N+`: that version or a later one.
    AtLeast(Version),
    /// `N..M`: both ends in.
    Between(Version, Version),
}

impl Range {
    fn parse(text: &str) -> Option<Self> {
        if let Some((low, high)) = text.split_once("..") {
            return Some(Self::Between(Version::parse(low)?, Version::parse(high)?));
        }
        match text.strip_suffix('+') {
            Some(low) => Version::parse(low).map(Self::AtLeast),
            None => Version::parse(text).map(Self::Line),
        }
    }

    /// Is a version in the range? The last end of `N..M` is in with its
    /// point releases, as `N` alone is: `22..24` takes 24.04.
    #[must_use]
    pub fn takes(&self, version: &Version) -> bool {
        match self {
            Self::Line(line) => line.leads(version),
            Self::AtLeast(low) => version.order(low).is_ge(),
            Self::Between(low, high) => {
                version.order(low).is_ge() && (version.order(high).is_le() || high.leads(version))
            }
        }
    }
}

/// What one `run` asks of the place it executes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct On {
    /// The token's value as written, which is how the predicate renders.
    text: String,
    /// `macos`, `windows`, `linux`, or a distribution's id.
    pub platform: String,
    /// `None` is `any`, written or left off.
    pub arch: Option<Arch>,
    /// `None` is every version.
    pub range: Option<Range>,
}

impl On {
    /// Read the value of an `on=` token.
    ///
    /// # Errors
    /// Text outside the grammar, with what to write in its place.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.is_empty() {
            return Err("on= needs a platform: on=<platform>[-<arch>[-<range>]]".into());
        }
        let in_class = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-+".contains(c);
        let segments: Vec<&str> = text.split('-').collect();
        if !text.chars().all(in_class) || segments[1..].iter().any(|s| s.is_empty()) {
            return Err(format!(
                "bad on= token: {text} (lowercase letters, digits, _ . - +)"
            ));
        }
        let is_arch = |s: &str| s == ANY_ARCH || Arch::parse(s).is_some();
        let lead = segments[0];
        if lead.is_empty() || is_arch(lead) || lead.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(format!(
                "on={text} leads with a platform: macos, windows, linux or a distribution's id"
            ));
        }
        let arch_at = segments.iter().position(|s| is_arch(s));
        let named = &segments[..arch_at.unwrap_or(segments.len())];
        for (i, seg) in named.iter().enumerate() {
            if seg.contains('+') {
                return Err(format!("bad on= token: {text} (a + ends a range)"));
            }
            if let Some((_, arch)) = ARCH_ALIASES.iter().find(|(alias, _)| alias == seg) {
                return Err(format!(
                    "on={text}: spell the arch {}, not {seg}",
                    arch.as_str()
                ));
            }
            if seg.starts_with(|c: char| c.is_ascii_digit()) {
                return Err(format!(
                    "on={text}: a range follows an arch — on={}-{ANY_ARCH}-{}",
                    named[..i].join("-"),
                    named[i..].join("-")
                ));
            }
        }
        let platform = named.join("-");
        let (arch, range) = match arch_at {
            None => (None, None),
            Some(at) => (
                Arch::parse(segments[at]),
                range_after(text, &segments[at + 1..])?,
            ),
        };
        if platform == "linux" && range.is_some() {
            return Err(format!(
                "on={text}: linux takes no range — a version means nothing across \
                 distributions; name the distribution (on=ubuntu-{})",
                segments[1..].join("-")
            ));
        }
        Ok(Self {
            text: text.to_string(),
            platform,
            arch,
            range,
        })
    }
}

/// The range in the segments after the arch: none, or exactly one.
fn range_after(text: &str, rest: &[&str]) -> Result<Option<Range>, String> {
    let one = match rest {
        [] => return Ok(None),
        [one] => one,
        _ => return Err(format!("on={text}: one range follows the arch")),
    };
    let range = Range::parse(one)
        .ok_or_else(|| format!("on={text}: a range is N, N+ or N..M in dotted numbers"))?;
    if let Range::Between(low, high) = &range {
        if low.order(high).is_gt() {
            return Err(format!(
                "on={text}: the range is empty — its first end is past its last"
            ));
        }
    }
    Ok(Some(range))
}

impl std::fmt::Display for On {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}
