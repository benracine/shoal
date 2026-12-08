//! Prints one summary line per strategy and loss rate for a few seeds.

use shoal_protocol::Strategy;
use shoal_sim::{Config, run};

#[expect(
    clippy::print_stdout,
    clippy::use_debug,
    reason = "a quick look at the numbers"
)]
fn main() {
    for loss in [0.0_f32, 0.3, 0.5] {
        for s in Strategy::ALL {
            for seed in 1..=3_u64 {
                let r = run(&Config::new(seed, s, loss));
                let m = r.summary();
                println!(
                    "loss {loss:.1} {:<15} seed {seed}: median {:6.0} m  p95 {:6.0} m  age {:6.0} s  tracking {:.2}  {:?}",
                    s.name(),
                    m.median_error_m,
                    m.p95_error_m,
                    m.median_status_age_s,
                    m.tracking_fraction,
                    m.outcomes
                );
            }
        }
    }
}
