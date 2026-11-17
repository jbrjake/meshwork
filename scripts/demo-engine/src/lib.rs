//! The engine under meshwork's demo. Rows buffer in memory until the
//! governor wakes and spills them to disk a batch at a time. A governor
//! that sleeps past the moment the buffer fills leaves ingest stalled:
//! the spill cliff. `spill::cliff` is the repro and `spill::batch` is the
//! fix's test; both read the wakeup interval from `config/engine.toml`.

pub mod spill {
    /// Rows the engine ingests per millisecond.
    const INGEST_ROWS_PER_MS: u64 = 600_000;
    /// Rows the in-memory buffer holds. Ingest stalls when it is full.
    const BUFFER_ROWS: u64 = 600_000_000;
    /// Milliseconds between governor wakeups when no config sets one.
    const DEFAULT_WAKEUP_MS: u64 = 1_500;

    /// Milliseconds between governor wakeups: `wakeup_ms` in
    /// `config/engine.toml`, else the default.
    pub fn wakeup_ms() -> u64 {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/config/engine.toml"))
            .ok()
            .and_then(|config| {
                config
                    .lines()
                    .find_map(|line| line.strip_prefix("wakeup_ms = ")?.trim().parse().ok())
            })
            .unwrap_or(DEFAULT_WAKEUP_MS)
    }

    /// Rows ingested when the buffer first fills, or `None` when `run_ms`
    /// of ingest never fills it. Each wakeup spills every whole batch of
    /// `batch_rows` and leaves the partial one buffered.
    pub fn stall_at(batch_rows: u64, wakeup_ms: u64, run_ms: u64) -> Option<u64> {
        let (mut buffered, mut ingested) = (0, 0);
        for ms in 1..=run_ms {
            buffered += INGEST_ROWS_PER_MS;
            ingested += INGEST_ROWS_PER_MS;
            if buffered >= BUFFER_ROWS {
                return Some(ingested);
            }
            if ms % wakeup_ms == 0 {
                buffered %= batch_rows;
            }
        }
        None
    }

    #[cfg(test)]
    const BATCH_SIZES: [u64; 4] = [16_384, 65_536, 262_144, 1_048_576];
    #[cfg(test)]
    const RUN_MS: u64 = 10_000;

    /// The repro: ten seconds of ingest at each batch size, reporting
    /// where each one stalls. It fails while any of them does.
    #[test]
    fn cliff() {
        let wakeup = wakeup_ms();
        let mut stalled = 0;
        for batch in BATCH_SIZES {
            match stall_at(batch, wakeup, RUN_MS) {
                Some(rows) => {
                    stalled += 1;
                    println!("spill: batch={batch} wakeup={wakeup}ms hit the cliff at {rows} rows");
                }
                None => println!("spill: batch={batch} wakeup={wakeup}ms ran {RUN_MS}ms clean"),
            }
        }
        assert_eq!(stalled, 0, "ingest stalled at {stalled} of 4 batch sizes");
    }

    /// The fix's test: every batch size rides out the run.
    #[test]
    fn batch() {
        let wakeup = wakeup_ms();
        for batch in BATCH_SIZES {
            assert_eq!(
                stall_at(batch, wakeup, RUN_MS),
                None,
                "batch={batch} stalls with the governor waking every {wakeup}ms"
            );
        }
    }
}
