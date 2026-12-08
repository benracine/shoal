//! Runs one seeded scenario and records its event log to `shoal.rrd`.

use core::error::Error;

use shoal_protocol::Strategy;
use shoal_sim::{Config, record, run};

/// Seed of the recording. The same seed is the same story, on any machine.
const SEED: u64 = 0x5EED_CAFE_F00D_D00D;

/// Runs the reference scenario and writes `shoal.rrd`.
///
/// # Errors
///
/// Fails if the recording cannot be written.
fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::new(SEED, Strategy::ValuePerByte, 0.3);
    let run = run(&config);
    record(&run, "shoal.rrd")?;
    let summary = run.summary();
    #[expect(clippy::print_stdout, reason = "the binary's one-line run summary")]
    {
        println!(
            "wrote shoal.rrd ({:.0} m median picture error, {} receptions)",
            summary.median_error_m,
            run.transmissions.len()
        );
    }
    Ok(())
}
