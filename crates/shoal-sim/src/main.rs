//! Runs one seeded scenario and records its event log to `output/shoal.rrd`.

use core::error::Error;
use std::fs;
use std::path::Path;

use shoal_protocol::Strategy;
use shoal_sim::{Config, record, run};

/// Seed of the recording. The same seed is the same story, on any machine.
const SEED: u64 = 0x5EED_CAFE_F00D_D00D;

/// Path of the curated recording, under the gitignored `output/` tree.
const RRD: &str = "output/shoal.rrd";

/// Runs the reference scenario and writes [`RRD`].
///
/// # Errors
///
/// Fails if the recording cannot be written.
fn main() -> Result<(), Box<dyn Error>> {
    let path = Path::new(RRD);
    if let Some(parent) = path.parent() {
        #[expect(
            clippy::create_dir,
            reason = "the curated recording lives under the gitignored output/ tree"
        )]
        fs::create_dir_all(parent)?;
    }
    let config = Config::new(SEED, Strategy::ValuePerByte, 0.3);
    let run = run(&config);
    record(&run, path)?;
    let summary = run.summary();
    #[expect(clippy::print_stdout, reason = "the binary's one-line run summary")]
    {
        println!(
            "wrote {RRD} ({:.0} m median picture error, {} receptions)",
            summary.median_error_m,
            run.transmissions.len()
        );
    }
    Ok(())
}
