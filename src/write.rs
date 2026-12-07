//! Writing-side helpers for hand-editable YAML frontmatter: values the
//! strict parser (and any other YAML reader) will round-trip unchanged.

/// Render a scalar for a frontmatter value: plain when safe, double-quoted
/// when YAML would misread it (trailing `:` — the `cargo test foo::` trap —
/// comments, leading indicators, bool/number lookalikes).
#[must_use]
pub fn yaml_scalar(s: &str) -> String {
    if needs_quoting(s) {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

/// Render a scalar for an item of a flow list (`key: [a, b]`): as
/// [`yaml_scalar`], and quoted too when it carries a bracket or a brace,
/// which end the list or open another inside it.
#[must_use]
pub fn yaml_flow_scalar(s: &str) -> String {
    if !needs_quoting(s) && s.contains(['[', ']', '{', '}']) {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        yaml_scalar(s)
    }
}

/// The value a refusal names when a verb's result would not parse: the
/// file is never written, so the task stays as it was.
///
/// # Errors
/// `text` is not a task file the parser reads.
pub fn refuse_unparseable(file_name: &str, text: &str) -> Result<(), String> {
    match crate::parse::parse_task_str(file_name, text) {
        crate::parse::ParsedTask::Valid(_) => Ok(()),
        crate::parse::ParsedTask::Invalid(inv) => Err(format!(
            "a value given here would leave the task file unparseable ({}) \u{2014} \
             nothing was written",
            inv.error
        )),
    }
}

/// Clamp text to a BYTE budget (MW-D5 — bytes, never lines), char-boundary
/// safe, with a visible `…` when anything was cut.
#[must_use]
pub fn clamp_bytes(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut cut = max.saturating_sub('…'.len_utf8());
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}…", &s[..cut])
}

fn needs_quoting(s: &str) -> bool {
    if s.is_empty() || s != s.trim() {
        return true;
    }
    if s.contains(": ") || s.contains(" #") || s.ends_with(':') || s.contains(',') {
        return true;
    }
    let first = s.chars().next().unwrap_or(' ');
    if "[]{}#&*!|>'\"%@`-?:".contains(first) {
        return true;
    }
    // Bool/number lookalikes would change type under YAML.
    matches!(
        s,
        "true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off"
    ) || s.parse::<f64>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_scalar_quotes_what_would_end_the_list() {
        assert_eq!(yaml_flow_scalar("a]b"), "\"a]b\"");
        assert_eq!(yaml_flow_scalar("other#x}y"), "\"other#x}y\"");
        assert_eq!(yaml_flow_scalar("plain"), "plain");
        assert_eq!(yaml_flow_scalar("a, b"), yaml_scalar("a, b"));
    }

    #[test]
    fn refuse_unparseable_passes_a_task_and_refuses_a_broken_one() {
        let good = "---\nid: zz-a1\ntitle: T\nstatus: open\n---\n\n## log\n- 2026-01-01 created\n";
        assert!(refuse_unparseable("zz-a1-t.md", good).is_ok());
        let broken = good.replace("status: open", "labels: [a]b]");
        let err = refuse_unparseable("zz-a1-t.md", &broken).unwrap_err();
        assert!(err.contains("nothing was written"), "{err}");
    }
}
