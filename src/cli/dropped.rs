//! What `drop` says and asks for beyond its transition line: the way back
//! under every drop, what the task was when that matters — in hand, or an
//! ask another repo's inbox showed — and a reason before either of those
//! goes.

use crate::parse::{Status, Task};

/// What a task was at the moment it is dropped.
pub(super) struct Dropped {
    /// It was `doing`.
    doing: bool,
    /// Who held it, when a claim was recorded.
    claimant: Option<String>,
    /// The repo it was addressed to, when it was an ask.
    ask_to: Option<String>,
}

impl Dropped {
    pub(super) fn of(task: &Task) -> Self {
        let repo = |to: &str| to.split('#').next().unwrap_or(to).to_string();
        Self {
            doing: task.status == Status::Doing,
            claimant: task.claimed_by.clone(),
            ask_to: task.to.as_deref().map(repo),
        }
    }

    /// The repo the dropped ask was addressed to.
    pub(super) fn ask_to(&self) -> Option<&str> {
        self.ask_to.as_deref()
    }

    /// Refuse a drop without `--reason` that takes work out of someone's
    /// hands or out of another repo's inbox. The refusal carries the call
    /// to make instead.
    pub(super) fn demand_reason(&self, id: &str) -> Result<(), String> {
        let mut facts = Vec::new();
        if self.doing {
            facts.push("it is doing".to_string());
        }
        if let Some(to) = &self.ask_to {
            facts.push(format!("it is an ask to {to}"));
        }
        if facts.is_empty() {
            return Ok(());
        }
        Err(format!(
            "cannot drop {id} without --reason: {} \u{2014} drop {id} --reason \"<why it stops>\"",
            facts.join(" and ")
        ))
    }

    /// The lines under the transition line: what the task was, then the
    /// way back.
    pub(super) fn print(&self, id: &str) {
        if self.doing {
            let held = self
                .claimant
                .as_ref()
                .map_or(String::new(), |who| format!(" \u{2014} claimed by {who}"));
            println!("{}", crate::cli::sanitize(&format!("it was doing{held}")));
        }
        if let Some(to) = &self.ask_to {
            println!(
                "{}",
                crate::cli::sanitize(&format!(
                    "it was an ask to {to} \u{2014} withdrawn from that repo's inbox"
                ))
            );
        }
        println!("way back: `reopen {id}`");
    }
}
