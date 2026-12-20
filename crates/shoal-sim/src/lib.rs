//! Run and inspect the glider survey used in Shoal’s plume studies.
//!
//! Start with [`Config::new`] and pass the configuration to [`run()`] for a
//! seeded simulation. [`Run`] contains snapshots of the fleet and the outcome
//! of each attempted sender-to-receiver delivery. Use [`record()`] to write
//! that log as a Rerun recording, or [`sweep`] to compare many seeds.
//!
//! The environment supplies the current and concentration field. The
//! vehicles move and sample that field; the protocol decides which readings
//! to put on the wire. This crate advances the clock and delivers frames.
//! The separate [whale-watch example] uses its own contact traces and
//! synthetic calls. It does not call [`run()`].
//!
//! [whale-watch example]: https://github.com/benracine/shoal/tree/main/crates/shoal-sim/examples

pub mod channel;
mod record;
pub mod rng;
mod run;
mod summary;
pub mod sweep;

pub use record::{RecordError, record};
pub use run::{Belief, Config, Outcome, Run, TICK_MS, Tick, Transmission, VehicleSample, run};
pub use summary::{EstimateCoverage, Summary};
