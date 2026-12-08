//! Seed sweep: one summary row per (strategy, loss, seed).

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use shoal_protocol::Strategy;

use crate::run::{Config, run};
use crate::summary::Summary;

/// Frame loss rates required by R3.2.
pub const LOSS_RATES: [f32; 4] = [0.0, 0.1, 0.3, 0.5];

/// One completed run in the sweep.
#[derive(Clone, Copy, Debug)]
pub struct SweepRow {
    /// Scenario seed.
    pub seed: u64,
    /// Sending strategy.
    pub strategy: Strategy,
    /// Channel frame loss probability.
    pub loss: f32,
    /// Run summary.
    pub summary: Summary,
}

/// Runs `seeds` × [`LOSS_RATES`] × [`Strategy::ALL`] and returns every row.
#[must_use]
pub fn collect(seeds: u64) -> Vec<SweepRow> {
    let mut rows = Vec::new();
    let last = seeds.max(1);
    for seed in 1..=last {
        for loss in LOSS_RATES {
            for strategy in Strategy::ALL {
                let summary = run(&Config::new(seed, strategy, loss)).summary();
                rows.push(SweepRow {
                    seed,
                    strategy,
                    loss,
                    summary,
                });
            }
        }
    }
    rows
}

/// Writes `rows` as CSV to `path` (parent dirs created).
///
/// # Errors
///
/// Returns I/O errors from creating or writing the file.
pub fn write_csv(path: impl AsRef<Path>, rows: &[SweepRow]) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut out = fs::File::create(path)?;
    writeln!(
        out,
        "seed,strategy,loss,median_error_m,p95_error_m,median_status_age_s,tracking_fraction,bytes_sent"
    )?;
    for row in rows {
        writeln!(
            out,
            "{},{},{:.3},{:.6},{:.6},{:.6},{:.6},{}",
            row.seed,
            row.strategy.name(),
            f64::from(row.loss),
            f64::from(row.summary.median_error_m),
            f64::from(row.summary.p95_error_m),
            f64::from(row.summary.median_status_age_s),
            f64::from(row.summary.tracking_fraction),
            row.summary.bytes_sent,
        )?;
    }
    Ok(())
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use std::fs;

    use shoal_protocol::Strategy;

    use super::{LOSS_RATES, SweepRow, write_csv};
    use crate::summary::Summary;

    #[test]
    fn loss_rates_match_r3_2() {
        let expected = [0.0_f32, 0.1, 0.3, 0.5];
        assert_eq!(LOSS_RATES.len(), expected.len(), "R3.2 loss grid length");
        for (got, want) in LOSS_RATES.iter().zip(expected) {
            assert!((got - want).abs() <= f32::EPSILON, "{got} vs {want}");
        }
    }

    #[test]
    fn csv_header_and_row_round_trip() {
        let dir = std::env::temp_dir().join("shoal-sweep-test");
        fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("sweep.csv");
        let rows = [SweepRow {
            seed: 7,
            strategy: Strategy::ValuePerByte,
            loss: 0.3,
            summary: Summary {
                median_error_m: 100.0,
                p95_error_m: 200.0,
                median_status_age_s: 30.0,
                tracking_fraction: 0.25,
                bytes_sent: 1_024,
                outcomes: [1, 2, 3, 4],
            },
        }];
        write_csv(&path, &rows).expect("write");
        let text = fs::read_to_string(&path).expect("read");
        assert!(text.contains("seed,strategy,loss"), "header");
        assert!(text.contains("value_per_byte"), "strategy name");
        assert!(text.contains(",0.300,"), "loss column");
        fs::remove_file(&path).expect("cleanup");
    }
}
