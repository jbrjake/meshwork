//! `perf_wall::` — what gate §7 decides from the numbers a `perf::` test
//! takes (DESIGN §14): the instruction-count wall, the wall-clock budget,
//! and the reference that says whether the machine can deliver the budget.
//! The decision reads no clock and spawns nothing, so its tests run in
//! every build; `perf::` takes the numbers, on a release build.

use std::collections::BTreeMap;

/// What gate §7 does with one test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The count is within its wall and the median within its budget.
    Pass,
    /// Fails: the count is over 1.5x its baseline. The code does more work.
    MoreWork,
    /// Fails: the median is over its budget, on a machine the reference
    /// reads as able to deliver it or on a system that holds no count.
    OverBudget,
    /// Passes, and the gate's line says so: the median is over its budget
    /// on a machine the reference reads as loaded.
    NotJudged,
}

/// The reference over this multiple of its baseline time reads the machine
/// as loaded.
pub const LOADED: f64 = 1.1;

/// The decision. `counts` is the lowest instruction count of a test's runs
/// beside its baseline count, `None` on a system that counts nothing;
/// `reference` is the reference's time as a multiple of its baseline time,
/// `None` where no baseline time is recorded.
pub fn judge(
    counts: Option<(u64, u64)>,
    median_ms: u128,
    budget_ms: u128,
    reference: Option<f64>,
) -> Verdict {
    if let Some((lowest, baseline)) = counts {
        if u128::from(lowest) * 2 > u128::from(baseline) * 3 {
            return Verdict::MoreWork;
        }
    }
    if median_ms < budget_ms {
        return Verdict::Pass;
    }
    match (counts, reference) {
        (Some(_), Some(slow)) if slow > LOADED => Verdict::NotJudged,
        _ => Verdict::OverBudget,
    }
}

/// The middle of `samples`: the fourth of seven.
pub fn median(samples: &[u128]) -> u128 {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

/// `part` as a multiple of `whole`, for a line a person reads.
#[allow(clippy::cast_precision_loss)] // counts and microseconds sit far inside f64's exact range
pub fn ratio(part: u128, whole: u128) -> f64 {
    part as f64 / whole as f64
}

/// `bench-baseline.json`: the instruction count each `perf::` test is held
/// to, and the reference's time on this machine when nothing loads it.
#[derive(Debug, Default)]
pub struct Baseline {
    counts: BTreeMap<String, u64>,
    reference_us: Option<u64>,
}

impl Baseline {
    /// Reads the file's text. A row that is not a whole number is an error,
    /// never a missing row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let whole = |key: &str, value: &serde_json::Value| {
            value
                .as_u64()
                .ok_or_else(|| format!("{key} is {value}, not a whole number"))
        };
        let file: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut baseline = Self::default();
        if let Some(rows) = file.get("instructions") {
            let rows = rows
                .as_object()
                .ok_or("instructions is not a table of counts")?;
            for (test, count) in rows {
                baseline.counts.insert(test.clone(), whole(test, count)?);
            }
        }
        if let Some(time) = file.get("reference_us") {
            baseline.reference_us = Some(whole("reference_us", time)?);
        }
        Ok(baseline)
    }

    /// The committed file.
    pub fn load() -> Self {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/bench-baseline.json");
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        Self::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// The count `test` is held to.
    pub fn count(&self, test: &str) -> Option<u64> {
        self.counts.get(test).copied()
    }

    /// The reference's time, in microseconds.
    pub fn reference_us(&self) -> Option<u64> {
        self.reference_us
    }

    /// The tests that have a row.
    pub fn tests(&self) -> Vec<&str> {
        self.counts.keys().map(String::as_str).collect()
    }
}

const QUIET: Option<f64> = Some(1.02);
const BUSY: Option<f64> = Some(1.9);

#[test]
fn a_count_over_its_wall_fails_at_any_load_and_any_time() {
    // 2.16x: the `prime` that loads the store two more times.
    let slowed = Some((1_077_000_000, 514_000_000));
    assert_eq!(judge(slowed, 76, 100, QUIET), Verdict::MoreWork);
    assert_eq!(judge(slowed, 76, 100, BUSY), Verdict::MoreWork);
    assert_eq!(judge(slowed, 139, 100, BUSY), Verdict::MoreWork);
    assert_eq!(judge(slowed, 139, 100, None), Verdict::MoreWork);
}

#[test]
fn the_wall_is_one_and_a_half_times_the_baseline() {
    assert_eq!(judge(Some((150, 100)), 10, 100, QUIET), Verdict::Pass);
    assert_eq!(judge(Some((151, 100)), 10, 100, QUIET), Verdict::MoreWork);
    // The count's two states are at most 1.34x apart: both are inside.
    assert_eq!(
        judge(Some((641_000_000, 510_000_000)), 40, 100, QUIET),
        Verdict::Pass
    );
}

#[test]
fn a_median_within_its_budget_passes_at_any_load() {
    let same = Some((514_000_000, 514_000_000));
    assert_eq!(judge(same, 99, 100, QUIET), Verdict::Pass);
    assert_eq!(judge(same, 99, 100, BUSY), Verdict::Pass);
    assert_eq!(judge(same, 99, 100, None), Verdict::Pass);
}

#[test]
fn a_median_over_its_budget_is_not_judged_on_a_loaded_machine() {
    let same = Some((514_000_000, 514_000_000));
    assert_eq!(judge(same, 139, 100, BUSY), Verdict::NotJudged);
    assert_eq!(judge(same, 100, 100, BUSY), Verdict::NotJudged);
    assert_eq!(judge(same, 139, 100, Some(1.11)), Verdict::NotJudged);
}

#[test]
fn a_median_over_its_budget_fails_on_a_machine_that_can_deliver_it() {
    let same = Some((514_000_000, 514_000_000));
    assert_eq!(judge(same, 139, 100, QUIET), Verdict::OverBudget);
    assert_eq!(judge(same, 100, 100, QUIET), Verdict::OverBudget);
    assert_eq!(judge(same, 139, 100, Some(LOADED)), Verdict::OverBudget);
    // No baseline time: nothing says the machine is loaded.
    assert_eq!(judge(same, 139, 100, None), Verdict::OverBudget);
}

#[test]
fn a_system_that_counts_nothing_holds_the_budget_at_any_load() {
    assert_eq!(judge(None, 99, 100, BUSY), Verdict::Pass);
    assert_eq!(judge(None, 139, 100, BUSY), Verdict::OverBudget);
    assert_eq!(judge(None, 139, 100, QUIET), Verdict::OverBudget);
}

#[test]
fn the_median_is_the_middle_sample() {
    assert_eq!(median(&[52, 40, 139, 41, 44, 39, 43]), 43);
    assert_eq!(median(&[7]), 7);
}

#[test]
fn a_ratio_is_part_over_whole() {
    assert!((ratio(3, 2) - 1.5).abs() < f64::EPSILON);
    assert!(ratio(85_152, 44_817) > LOADED);
}

#[test]
fn baseline_reads_counts_and_the_reference() {
    let base = Baseline::parse(
        r#"{"instructions": {"prime_1k": 514000000, "ready_1k_cold": 422000000}, "reference_us": 44817}"#,
    )
    .unwrap();
    assert_eq!(base.count("prime_1k"), Some(514_000_000));
    assert_eq!(base.count("stats_1k_cold"), None);
    assert_eq!(base.reference_us(), Some(44_817));
    assert_eq!(base.tests(), ["prime_1k", "ready_1k_cold"]);
}

#[test]
fn baseline_without_a_reference_has_none() {
    let base = Baseline::parse(r#"{"instructions": {"prime_1k": 514000000}}"#).unwrap();
    assert_eq!(base.count("prime_1k"), Some(514_000_000));
    assert_eq!(base.reference_us(), None);
}

#[test]
fn baseline_refuses_a_row_that_is_not_a_whole_number() {
    for bad in [
        r#"{"instructions": {"prime_1k": 514.5}}"#,
        r#"{"instructions": {"prime_1k": "514"}}"#,
        r#"{"instructions": {"prime_1k": 514}, "reference_us": "fast"}"#,
        r#"{"instructions": [514]}"#,
        "not json",
    ] {
        assert!(Baseline::parse(bad).is_err(), "{bad}");
    }
}

/// The committed file has a count for every `perf::` test, a row for
/// nothing else, and the reference's time.
#[test]
fn committed_baseline_has_a_row_for_every_perf_test() {
    let mut tests: Vec<&str> = include_str!("perf.rs")
        .split("Bench::new(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    tests.sort_unstable();
    assert_eq!(tests.len(), 7, "{tests:?}");
    let base = Baseline::load();
    assert_eq!(base.tests(), tests);
    assert!(base.reference_us().is_some());
}
