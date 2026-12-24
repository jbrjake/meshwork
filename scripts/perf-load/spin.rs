//! The reference workload: a fixed count of xorshift steps on one thread.
//! It reads no file and makes no system call until it prints, so its
//! instruction count is the same on every run and its time is the
//! machine's.
//!
//! `rustc -O scripts/perf-load/spin.rs -o <out>/spin && <out>/spin 30000000`

fn main() {
    let steps: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("usage: spin <steps>");
    let mut x: u64 = 88_172_645_463_325_252;
    let mut acc: u64 = 0;
    for _ in 0..steps {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        acc = acc.wrapping_add(x);
    }
    println!("{acc}");
}
