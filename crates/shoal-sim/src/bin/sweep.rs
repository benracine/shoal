//! Seed sweep: write one CSV row per strategy × loss × seed.

use core::error::Error;
use std::env;
use std::process::ExitCode;

use shoal_sim::sweep::{collect_from, write_csv, write_parquet};

/// Default CSV path under the gitignored `output/` tree.
const OUT_CSV: &str = "output/sweep.csv";
/// Default Parquet path beside the CSV.
const OUT_PARQUET: &str = "output/sweep.parquet";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            #[expect(clippy::print_stderr, reason = "binary error path")]
            {
                eprintln!("sweep failed: {err}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Runs the configured seed sweep and writes CSV plus Parquet.
///
/// # Errors
///
/// Returns I/O errors from creating or writing the output paths.
fn run() -> Result<(), Box<dyn Error>> {
    let seeds = env::var("SHOAL_SWEEP_SEEDS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(100);
    let csv_path = env::var("SHOAL_SWEEP_OUT").unwrap_or_else(|_| OUT_CSV.to_owned());
    let parquet_path = env::var("SHOAL_SWEEP_PARQUET").unwrap_or_else(|_| {
        csv_path
            .strip_suffix(".csv")
            .map_or_else(|| OUT_PARQUET.to_owned(), |stem| format!("{stem}.parquet"))
    });
    let first = env::var("SHOAL_SWEEP_FIRST_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(1);
    let rows = collect_from(first, seeds);
    write_csv(&csv_path, &rows)?;
    write_parquet(&parquet_path, &rows)?;
    #[expect(clippy::print_stdout, reason = "the binary's one-line summary")]
    {
        println!(
            "wrote {csv_path} and {parquet_path} ({} rows, {seeds} seeds)",
            rows.len()
        );
    }
    Ok(())
}
