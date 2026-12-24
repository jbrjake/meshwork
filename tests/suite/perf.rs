//! `perf::` — gate §7 (DESIGN §14, MW-C4): cold `ready` <100ms at 1K tasks,
//! `portfolio ready` and the widest `portfolio strand` <1s at 20 repos, cold
//! `prime` <100ms at 1K comment-tailed tasks; N≥7 reps. Each run gives its
//! wall-clock time and, on macOS, the instructions it retired, and the
//! reference is timed before each run. `perf_wall::judge` decides: the
//! lowest count over 1.5x its row of bench-baseline.json fails at any load,
//! and a median over its budget fails on a machine the reference reads as
//! able to deliver it. Budgets are defined for RELEASE builds on the owned
//! machines — §7 runs `cargo test --release -- --ignored perf::`; under a
//! debug build (gate §3's --include-ignored sweep) the tests print a note
//! and skip, because a debug number is not the held quantity. Corpora are
//! seeded and deterministic. A test prints `perf-median <name> <ms>`,
//! `perf-count <name> <instructions> <of its row>x`, `perf-reference <name>
//! <us> <of its row>x`, and `perf-not-judged <name> …` when its budget went
//! unjudged: gate §7's line and scripts/check-perf.sh's reseed read them.

use crate::perf_wall::{judge, median, ratio, Baseline, Verdict};
use crate::synth::{synth_store, synth_store_commented, Lcg};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{Read as _, Seek as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

const REPS: usize = 7;

/// Like e2e's helper but local to perf: hermetic HOME, no ambient registry.
fn meshwork_at(dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_meshwork"));
    cmd.current_dir(dir);
    cmd.env("HOME", dir);
    cmd.env_remove("MESHWORK_PORTFOLIO");
    cmd
}

/// The reference: a fixed count of xorshift steps on one thread. It reads
/// no file and makes no system call, so its instructions are the same on
/// every run and its time is the machine's. Microseconds.
fn reference_us() -> u128 {
    let t = Instant::now();
    let mut x: u64 = 88_172_645_463_325_252;
    let mut acc: u64 = 0;
    for _ in 0..std::hint::black_box(30_000_000_u64) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        acc = acc.wrapping_add(x);
    }
    std::hint::black_box(acc);
    t.elapsed().as_micros()
}

/// Waits for `child` to exit, leaves it unreaped, and reads the
/// instructions it retired: the kernel keeps an exited child's counters
/// until its parent reaps it, and answers the parent with no privilege.
/// The count is the child's own, never its children's. `None` where the
/// kernel counts nothing.
#[cfg(target_os = "macos")]
fn retired(child: &Child) -> Option<u64> {
    let pid = libc::pid_t::try_from(child.id()).ok()?;
    let mut exited = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
    // SAFETY: `exited` is storage for one siginfo_t, which waitid only
    // writes; the id is a child this process spawned and has not reaped.
    while unsafe {
        libc::waitid(
            libc::P_PID,
            child.id(),
            exited.as_mut_ptr(),
            libc::WEXITED | libc::WNOWAIT,
        )
    } != 0
    {
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return None;
        }
    }
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SAFETY: the RUSAGE_INFO_V4 flavor writes one rusage_info_v4 into the
    // buffer, which is storage for exactly one.
    let read =
        unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, usage.as_mut_ptr().cast()) };
    // SAFETY: every field is an integer, so the zeroed storage is a value
    // whether or not the call wrote it.
    let usage = unsafe { usage.assume_init() };
    (read == 0 && usage.ri_instructions > 0).then_some(usage.ri_instructions)
}

#[cfg(not(target_os = "macos"))]
fn retired(_: &Child) -> Option<u64> {
    None
}

fn text_of(mut file: File) -> String {
    let mut text = String::new();
    file.rewind().unwrap();
    file.read_to_string(&mut text).unwrap();
    text
}

/// One test's runs and what gate §7 holds them to.
struct Bench {
    name: &'static str,
    budget_ms: u128,
    wall_ms: Vec<u128>,
    counts: Vec<u64>,
    reference_us: Vec<u128>,
}

impl Bench {
    fn new(name: &'static str, budget_ms: u128) -> Self {
        Self {
            name,
            budget_ms,
            wall_ms: Vec::new(),
            counts: Vec::new(),
            reference_us: Vec::new(),
        }
    }

    /// Times the reference, then one run of `cmd` to a clean exit, and
    /// returns what the run printed. The run writes to files: a pipe would
    /// have to be drained before the child can be waited for unreaped.
    fn run(&mut self, cmd: &mut Command) -> String {
        self.reference_us.push(reference_us());
        let (out, err) = (tempfile::tempfile().unwrap(), tempfile::tempfile().unwrap());
        cmd.stdin(Stdio::null())
            .stdout(out.try_clone().unwrap())
            .stderr(err.try_clone().unwrap());
        let t = Instant::now();
        let mut child = cmd.spawn().unwrap();
        let count = retired(&child);
        let status = child.wait().unwrap();
        self.wall_ms.push(t.elapsed().as_millis());
        self.counts.extend(count);
        assert!(
            status.success(),
            "{}: {cmd:?} exited {status}: {}",
            self.name,
            text_of(err)
        );
        text_of(out)
    }

    /// Prints the test's lines and fails it on a count over its wall or on
    /// a median over a budget the machine can deliver. Under
    /// `UPDATE_BASELINE=1` the count is taken for the reseed, not held.
    fn hold(self) {
        let (name, budget_ms) = (self.name, self.budget_ms);
        let median_ms = median(&self.wall_ms);
        let reference_us = median(&self.reference_us);
        let baseline = Baseline::load();
        let reseed = std::env::var_os("UPDATE_BASELINE").is_some_and(|v| v == "1");
        let held = self.counts.iter().copied().min().map(|lowest| {
            let row = if reseed {
                Some(lowest)
            } else {
                baseline.count(name)
            };
            let row = row.unwrap_or_else(|| {
                panic!(
                    "{name}: no instruction count in bench-baseline.json \
                     (UPDATE_BASELINE=1 scripts/check-perf.sh seeds one)"
                )
            });
            (lowest, row)
        });
        let slow = baseline
            .reference_us()
            .map(|quiet| ratio(reference_us, quiet.into()));

        println!("perf-median {name} {median_ms}");
        if let Some((lowest, row)) = held {
            let of_row = ratio(lowest.into(), row.into());
            println!("perf-count {name} {lowest} {of_row:.2}x");
        }
        match slow {
            Some(slow) => println!("perf-reference {name} {reference_us} {slow:.2}x"),
            None => println!("perf-reference {name} {reference_us}"),
        }
        match judge(held, median_ms, budget_ms, slow) {
            Verdict::Pass => {}
            Verdict::NotJudged => println!(
                "perf-not-judged {name} {median_ms}ms on a {budget_ms}ms budget, machine {:.2}x slow",
                slow.unwrap_or(1.0)
            ),
            Verdict::MoreWork => {
                let (lowest, row) = held.unwrap_or_default();
                panic!(
                    "{name}: {lowest} instructions at the lowest of {} runs, over 1.5x the \
                     {row} in bench-baseline.json: the code does more work. A crossing the \
                     director approves is reseeded (UPDATE_BASELINE=1 scripts/check-perf.sh).",
                    self.counts.len()
                )
            }
            Verdict::OverBudget => {
                let machine = match (held, slow) {
                    (Some(_), Some(slow)) => format!(
                        " with the reference at {slow:.2}x its row: \
                         the machine can deliver the budget, so the code waits"
                    ),
                    _ => String::new(),
                };
                panic!("{name}: wall-clock median {median_ms}ms >= {budget_ms}ms{machine}")
            }
        }
    }
}

fn git_init(dir: &Path) {
    crate::common::git(dir, &["init", "-q"]);
}

/// MW-C4: cold `ready` at 1,000 tasks — parse + plan + query per
/// invocation, process start included.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn ready_1k_cold() {
    if cfg!(debug_assertions) {
        eprintln!("perf::ready_1k_cold: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("synth1k");
    synth_store(&repo, "pf", 1000, &mut Lcg(11));
    git_init(&repo);

    let mut bench = Bench::new("ready_1k_cold", 100);
    for _ in 0..REPS {
        bench.run(meshwork_at(&repo).arg("ready"));
    }
    bench.hold();
}

/// Gate §7 covers the `SessionStart` hot path (mw-4m169xc): cold `prime`
/// at 1K tasks, every task carrying a 3-comment tail — parse-time input
/// is the axis that grows without bound; read-time output is already
/// byte-capped (§7). Same 100ms family budget as `ready`: while this
/// holds, the `.cache/tasks.jsonl` projection stays deferrable.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn prime_1k() {
    if cfg!(debug_assertions) {
        eprintln!("perf::prime_1k: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("synth1k");
    synth_store_commented(&repo, "pf", 1000, &mut Lcg(11), 3);
    git_init(&repo);

    let mut bench = Bench::new("prime_1k", 100);
    for _ in 0..REPS {
        bench.run(meshwork_at(&repo).arg("prime"));
    }
    bench.hold();
}

/// `start` at 1K comment-tailed tasks, on the `ready` and `prime` budget:
/// the verb an agent runs at every pick-up — locate, red-check, write,
/// then the store loaded once more for the unwired mentions around the
/// task. Each rep starts a task of its own that names another with no
/// edge, so the scan has a row to find; its verify is a file test, so
/// nothing is spawned and the time is the verb's.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn start_1k() {
    if cfg!(debug_assertions) {
        eprintln!("perf::start_1k: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("synth1k");
    synth_store_commented(&repo, "pf", 1000, &mut Lcg(11), 3);
    for rep in 0..REPS {
        std::fs::write(
            repo.join(format!("docs/meshwork/pf-9{rep:06x}-picked-up-{rep}.md")),
            format!(
                "---\nid: pf-9{rep:06x}\ntitle: Picked up {rep}\nstatus: open\n\
                 category: synth/load\nverify: exists never-written.txt\n\
                 created: 2026-07-01\n---\nStarts beside pf-9{:06x}.\n\n\
                 ## log\n- 2026-07-01 created\n",
                (rep + 1) % REPS
            ),
        )
        .unwrap();
    }
    git_init(&repo);

    let mut bench = Bench::new("start_1k", 100);
    for rep in 0..REPS {
        let out = bench.run(meshwork_at(&repo).args(["start", &format!("pf-9{rep:06x}")]));
        assert!(out.contains("named with no edge between them"), "{out}");
    }
    bench.hold();
}

/// The derived projection's budget (PROPOSAL-analytics §7, the MW-C4
/// portfolio number): `q` over `pulse` cold at 1K tasks ≤ 1 s — every
/// view registered and the whole tree planned and run, process start
/// included. `q` over the six tables alone never registers a view and
/// stays on the `ready` budget.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn q_pulse_1k_cold() {
    if cfg!(debug_assertions) {
        eprintln!("perf::q_pulse_1k_cold: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("synth1k");
    synth_store(&repo, "pf", 1000, &mut Lcg(11));
    git_init(&repo);

    let mut bench = Bench::new("q_pulse_1k_cold", 1000);
    for _ in 0..REPS {
        bench.run(meshwork_at(&repo).args(["q", "SELECT * FROM pulse"]));
    }
    bench.hold();
}

/// The `stats` budget (PROPOSAL-analytics §7, mw-549rh9w): every table
/// cold at 1K tasks ≤ 1 s — the projection registered, ten canned
/// queries planned and run, process start included.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn stats_1k_cold() {
    if cfg!(debug_assertions) {
        eprintln!("perf::stats_1k_cold: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("synth1k");
    synth_store(&repo, "pf", 1000, &mut Lcg(11));
    git_init(&repo);

    let mut bench = Bench::new("stats_1k_cold", 1000);
    for _ in 0..REPS {
        bench.run(meshwork_at(&repo).arg("stats"));
    }
    bench.hold();
}

/// Twenty synthetic repos of 50 tasks under `root`, `synth00`…`synth19`
/// with aliases `s00`…`s19`, and the portfolio directory that registers
/// them.
fn synth_portfolio(root: &Path) -> std::path::PathBuf {
    let mut lcg = Lcg(23);
    let mut repos_toml = String::new();
    let mut paths = String::from("[paths]\n");
    for r in 0..20 {
        let name = format!("synth{r:02}");
        let repo = root.join(&name);
        synth_store(&repo, &format!("s{r:02}"), 50, &mut lcg);
        let _ = write!(
            repos_toml,
            "[[repo]]\nname = \"{name}\"\nremote = \"x\"\n\n"
        );
        let _ = writeln!(paths, "\"{name}\" = \"{}\"", repo.display());
    }
    let portfolio = root.join("portfolio");
    std::fs::create_dir_all(&portfolio).unwrap();
    std::fs::write(portfolio.join("repos.toml"), repos_toml).unwrap();
    std::fs::write(portfolio.join("repos.local.toml"), paths).unwrap();
    portfolio
}

/// The strand read on the portfolio budget: `portfolio strand` over the
/// same 20 repos, from a root that needs every task of every store. That
/// is the widest strand the union has, so the walk, every store's queue
/// and the wait count of every ready task are all in the time.
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn portfolio_strand_20_repos() {
    if cfg!(debug_assertions) {
        eprintln!("perf::portfolio_strand_20_repos: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let portfolio = synth_portfolio(dir.path());
    let mut needs = Vec::new();
    for r in 0..20 {
        for i in 0..50 {
            let home = if r == 0 {
                String::new()
            } else {
                format!("synth{r:02}#")
            };
            needs.push(format!("{home}s{r:02}-{i:07x}"));
        }
    }
    std::fs::write(
        dir.path()
            .join("synth00/docs/meshwork/s00-root000-strand-root.md"),
        format!(
            "---\nid: s00-root000\ntitle: Synthetic strand root\nstatus: open\n\
             category: synth/load\nverify: \"true\"\nneeds: [{}]\n\
             created: 2026-07-01\n---\nThe root of the widest strand.\n\n\
             ## log\n- 2026-07-01 created\n",
            needs.join(", ")
        ),
    )
    .unwrap();

    let mut bench = Bench::new("portfolio_strand_20_repos", 1000);
    for rep in 0..REPS {
        let text = bench.run(
            meshwork_at(dir.path())
                .env("MESHWORK_PORTFOLIO", &portfolio)
                .args(["portfolio", "strand", "synth00#s00-root000"]),
        );
        if rep == 0 {
            // The timed read is the wide one: every store, and more ready
            // blockers than the text shows.
            let first = text.lines().next().unwrap_or_default();
            assert!(first.contains(" in 20 stores, "), "{first}");
            assert!(text.contains("more (--json for the rest)"), "{text}");
        }
    }
    bench.hold();
}

/// MW-C4: `portfolio ready` over 20 registered repos (50 tasks each).
#[test]
#[ignore = "gate §7 runs perf:: on release builds (MW-C4)"]
fn portfolio_20_repos() {
    if cfg!(debug_assertions) {
        eprintln!("perf::portfolio_20_repos: budgets are release-only; skipping in debug");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let portfolio = synth_portfolio(dir.path());

    let mut bench = Bench::new("portfolio_20_repos", 1000);
    for _ in 0..REPS {
        bench.run(
            meshwork_at(dir.path())
                .env("MESHWORK_PORTFOLIO", &portfolio)
                .args(["portfolio", "ready"]),
        );
    }
    bench.hold();
}
