//! Writes the corpora gate section 7 times, to a directory that outlives
//! the run, so a script can time the release binary on them. The stores
//! come from the generator `perf::` uses, with its seeds.
//!
//! `rustc -O scripts/perf-load/corpus.rs -o <out>/corpus && <out>/corpus <dir>`

#[path = "../../tests/suite/synth.rs"]
mod synth;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use synth::{synth_store, synth_store_commented, Lcg};

/// `perf::synth_portfolio`: twenty repos of 50 tasks and their registry.
fn synth_portfolio(root: &Path) -> PathBuf {
    let mut lcg = Lcg(23);
    let mut repos_toml = String::new();
    let mut paths = String::from("[paths]\n");
    for r in 0..20 {
        let name = format!("synth{r:02}");
        let repo = root.join(&name);
        synth_store(&repo, &format!("s{r:02}"), 50, &mut lcg);
        let _ = write!(repos_toml, "[[repo]]\nname = \"{name}\"\nremote = \"x\"\n\n");
        let _ = writeln!(paths, "\"{name}\" = \"{}\"", repo.display());
    }
    let portfolio = root.join("portfolio");
    std::fs::create_dir_all(&portfolio).unwrap();
    std::fs::write(portfolio.join("repos.toml"), repos_toml).unwrap();
    std::fs::write(portfolio.join("repos.local.toml"), paths).unwrap();
    portfolio
}

/// The root `perf::portfolio_strand_20_repos` adds: it needs every task
/// of every store.
fn strand_root(root: &Path) {
    let mut needs = Vec::new();
    for r in 0..20 {
        for i in 0..50 {
            let home = if r == 0 { String::new() } else { format!("synth{r:02}#") };
            needs.push(format!("{home}s{r:02}-{i:07x}"));
        }
    }
    std::fs::write(
        root.join("synth00/docs/meshwork/s00-root000-strand-root.md"),
        format!(
            "---\nid: s00-root000\ntitle: Synthetic strand root\nstatus: open\n\
             category: synth/load\nverify: \"true\"\nneeds: [{}]\n\
             created: 2026-07-01\n---\nThe root of the widest strand.\n\n\
             ## log\n- 2026-07-01 created\n",
            needs.join(", ")
        ),
    )
    .unwrap();
}

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("usage: corpus <dir>"));
    // prime_1k: 1,000 tasks, three comments each.
    synth_store_commented(&root.join("commented/synth1k"), "pf", 1000, &mut Lcg(11), 3);
    // ready_1k_cold, q_pulse_1k_cold, stats_1k_cold: 1,000 tasks.
    synth_store(&root.join("plain/synth1k"), "pf", 1000, &mut Lcg(11));
    // portfolio_20_repos, then the same with the strand's root.
    synth_portfolio(&root.join("portfolio"));
    synth_portfolio(&root.join("strand"));
    strand_root(&root.join("strand"));
}
