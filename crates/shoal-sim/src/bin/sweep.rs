//! Seed sweep: write one CSV row per strategy × loss × seed.

use core::error::Error;
use std::env;
use std::process::ExitCode;

use shoal_sim::sweep::{collect, write_csv};

/// Default path under the gitignored `output/` tree.
const OUT: &str = "output/sweep.csv";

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

/// Runs the configured seed sweep and writes CSV.
///
/// # Errors
///
/// Returns I/O errors from creating or writing the output path.
fn run() -> Result<(), Box<dyn Error>> {
    let seeds = env::var("SHOAL_SWEEP_SEEDS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(3);
    let path = env::var("SHOAL_SWEEP_OUT").unwrap_or_else(|_| OUT.to_owned());
    let rows = collect(seeds);
    write_csv(&path, &rows)?;
    #[expect(clippy::print_stdout, reason = "the binary's one-line summary")]
    {
        println!("wrote {path} ({} rows, {seeds} seeds)", rows.len());
    }
    Ok(())
}
