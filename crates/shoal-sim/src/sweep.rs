//! Seed sweep: one summary row per (strategy, loss, seed).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;

use arrow::array::{Float64Array, StringArray, UInt64Array};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use shoal_protocol::Strategy;

use crate::run::{Config, run};
use crate::summary::{EstimateCoverage, Summary};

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
    /// Separate estimate coverage and estimated-only location errors.
    pub coverage: EstimateCoverage,
}

/// Runs `seeds` × [`LOSS_RATES`] × [`Strategy::ALL`] and returns every row.
#[must_use]
pub fn collect(seeds: u64) -> Vec<SweepRow> {
    collect_from(1, seeds)
}

/// Runs a contiguous reproducible seed slice without changing its settings.
#[must_use]
pub fn collect_from(first: u64, seeds: u64) -> Vec<SweepRow> {
    let mut rows = Vec::new();
    let last = first.saturating_add(seeds.max(1).saturating_sub(1));
    for seed in first..=last {
        for loss in LOSS_RATES {
            for strategy in Strategy::ALL {
                let run = run(&Config::new(seed, strategy, loss));
                rows.push(SweepRow {
                    seed,
                    strategy,
                    loss,
                    summary: run.summary(),
                    coverage: run.estimate_coverage(),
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
    let mut out = File::create(path)?;
    writeln!(
        out,
        "seed,strategy,loss,median_error_m,p95_error_m,median_status_age_s,tracking_fraction,bytes_sent,estimate_fraction,estimated_median_error_m,estimated_p90_error_m"
    )?;
    for row in rows {
        let estimate =
            |value: Option<f32>| value.map_or_else(String::new, |v| format!("{:.6}", f64::from(v)));
        writeln!(
            out,
            "{},{},{:.3},{:.6},{:.6},{:.6},{:.6},{},{:.6},{},{}",
            row.seed,
            row.strategy.name(),
            f64::from(row.loss),
            f64::from(row.summary.median_error_m),
            f64::from(row.summary.p95_error_m),
            f64::from(row.summary.median_status_age_s),
            f64::from(row.summary.tracking_fraction),
            row.summary.bytes_sent,
            f64::from(row.coverage.fraction),
            estimate(row.coverage.median_m),
            estimate(row.coverage.p90_m),
        )?;
    }
    Ok(())
}

/// Writes `rows` as a single-row-group Parquet file (parent dirs created).
///
/// # Errors
///
/// Returns I/O errors from creating or writing the file, or from building the
/// Arrow batch / Parquet writer.
pub fn write_parquet(path: impl AsRef<Path>, rows: &[SweepRow]) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let batch = record_batch(rows)?;
    let file = File::create(path)?;
    let props = WriterProperties::builder()
        .set_compression(Compression::SNAPPY)
        .build();
    let mut writer = ArrowWriter::try_new(file, batch.schema(), Some(props)).map_err(arrow_io)?;
    writer.write(&batch).map_err(arrow_io)?;
    let _metadata = writer.close().map_err(arrow_io)?;
    Ok(())
}

/// Builds one Arrow batch for the sweep schema.
///
/// # Errors
///
/// Returns an I/O error if Arrow rejects the column layout.
fn record_batch(rows: &[SweepRow]) -> io::Result<RecordBatch> {
    let seed: Vec<u64> = rows.iter().map(|r| r.seed).collect();
    let strategy: Vec<&str> = rows.iter().map(|r| r.strategy.name()).collect();
    let loss: Vec<f64> = rows.iter().map(|r| f64::from(r.loss)).collect();
    let median_error: Vec<f64> = rows
        .iter()
        .map(|r| f64::from(r.summary.median_error_m))
        .collect();
    let p95_error: Vec<f64> = rows
        .iter()
        .map(|r| f64::from(r.summary.p95_error_m))
        .collect();
    let status_age: Vec<f64> = rows
        .iter()
        .map(|r| f64::from(r.summary.median_status_age_s))
        .collect();
    let tracking: Vec<f64> = rows
        .iter()
        .map(|r| f64::from(r.summary.tracking_fraction))
        .collect();
    let bytes_sent: Vec<u64> = rows.iter().map(|r| r.summary.bytes_sent).collect();
    let coverage: Vec<f64> = rows
        .iter()
        .map(|r| f64::from(r.coverage.fraction))
        .collect();
    let estimated_median: Vec<Option<f64>> = rows
        .iter()
        .map(|r| r.coverage.median_m.map(f64::from))
        .collect();
    let estimated_p90: Vec<Option<f64>> = rows
        .iter()
        .map(|r| r.coverage.p90_m.map(f64::from))
        .collect();
    RecordBatch::try_new(
        sweep_schema(),
        vec![
            Arc::new(UInt64Array::from(seed)),
            Arc::new(StringArray::from(strategy)),
            Arc::new(Float64Array::from(loss)),
            Arc::new(Float64Array::from(median_error)),
            Arc::new(Float64Array::from(p95_error)),
            Arc::new(Float64Array::from(status_age)),
            Arc::new(Float64Array::from(tracking)),
            Arc::new(UInt64Array::from(bytes_sent)),
            Arc::new(Float64Array::from(coverage)),
            Arc::new(Float64Array::from(estimated_median)),
            Arc::new(Float64Array::from(estimated_p90)),
        ],
    )
    .map_err(arrow_io)
}

/// Declares the stable column order for the per-run export.
fn sweep_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("seed", DataType::UInt64, false),
        Field::new("strategy", DataType::Utf8, false),
        Field::new("loss", DataType::Float64, false),
        Field::new("median_error_m", DataType::Float64, false),
        Field::new("p95_error_m", DataType::Float64, false),
        Field::new("median_status_age_s", DataType::Float64, false),
        Field::new("tracking_fraction", DataType::Float64, false),
        Field::new("bytes_sent", DataType::UInt64, false),
        Field::new("estimate_fraction", DataType::Float64, false),
        Field::new("estimated_median_error_m", DataType::Float64, true),
        Field::new("estimated_p90_error_m", DataType::Float64, true),
    ]))
}

/// Maps Arrow/Parquet errors into [`io::Error`] for the sweep binary surface.
fn arrow_io(err: impl core::error::Error) -> io::Error {
    io::Error::other(err.to_string())
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use std::fs;

    use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
    use shoal_protocol::Strategy;

    use super::{LOSS_RATES, SweepRow, write_csv, write_parquet};
    use crate::summary::{EstimateCoverage, Summary};

    fn sample_row() -> SweepRow {
        SweepRow {
            seed: 7,
            strategy: Strategy::ValuePerByte,
            coverage: EstimateCoverage {
                fraction: 0.75,
                median_m: Some(80.0),
                p90_m: Some(125.0),
            },
            loss: 0.3,
            summary: Summary {
                median_error_m: 100.0,
                p95_error_m: 200.0,
                median_status_age_s: 30.0,
                tracking_fraction: 0.25,
                bytes_sent: 1_024,
                outcomes: [1, 2, 3, 4],
            },
        }
    }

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
        let dir = std::env::temp_dir().join("shoal-sweep-csv-test");
        fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("sweep.csv");
        let rows = [sample_row()];
        write_csv(&path, &rows).expect("write");
        let text = fs::read_to_string(&path).expect("read");
        assert!(text.contains("seed,strategy,loss"), "header");
        assert!(text.contains("value_per_byte"), "strategy name");
        assert!(text.contains(",0.300,"), "loss column");
        assert!(
            text.contains(",0.750000,80.000000,125.000000"),
            "coverage columns"
        );
        fs::remove_file(&path).expect("cleanup");
    }

    #[test]
    fn parquet_round_trip_keeps_strategy_loss_and_error() {
        let dir = std::env::temp_dir().join("shoal-sweep-parquet-test");
        fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("sweep.parquet");
        let rows = [sample_row()];
        write_parquet(&path, &rows).expect("write parquet");

        let file = fs::File::open(&path).expect("open parquet");
        let reader = ParquetRecordBatchReaderBuilder::try_new(file)
            .expect("reader")
            .build()
            .expect("build");
        let batches: Vec<_> = reader.collect::<Result<_, _>>().expect("batches");
        assert_eq!(batches.len(), 1, "one row group");
        let batch = batches.first().expect("batch");
        assert_eq!(batch.num_rows(), 1, "one sweep row");

        let strategy = batch
            .column(1)
            .as_any()
            .downcast_ref::<arrow::array::StringArray>()
            .expect("strategy utf8");
        assert_eq!(strategy.value(0), "value_per_byte", "strategy");

        let loss = batch
            .column(2)
            .as_any()
            .downcast_ref::<arrow::array::Float64Array>()
            .expect("loss f64");
        assert!(
            (loss.value(0) - f64::from(0.3_f32)).abs() < 1e-12_f64,
            "loss {}",
            loss.value(0)
        );

        let err = batch
            .column(3)
            .as_any()
            .downcast_ref::<arrow::array::Float64Array>()
            .expect("median_error_m f64");
        assert!(
            (err.value(0) - 100.0_f64).abs() < 1e-6_f64,
            "median_error_m"
        );

        let coverage = batch
            .column_by_name("estimate_fraction")
            .and_then(|column| column.as_any().downcast_ref::<arrow::array::Float64Array>())
            .expect("estimate_fraction f64");
        assert!((coverage.value(0) - 0.75).abs() < f64::EPSILON, "coverage");
        fs::remove_file(&path).expect("cleanup");
    }
}
