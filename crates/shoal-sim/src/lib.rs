//! Deterministic discrete-event simulation of a glider fleet that shares
//! one acoustic channel.
//!
//! [`run()`] plays one seeded scenario and returns its complete event log as
//! a [`Run`]. The Rerun recording and the seed-sweep results are both built
//! from that log, never from live state.

pub mod channel;
mod record;
pub mod rng;
mod run;
mod summary;
pub mod sweep;

pub use record::{RecordError, record};
pub use run::{Belief, Config, Outcome, Run, TICK_MS, Tick, Transmission, VehicleSample, run};
pub use summary::{EstimateCoverage, Summary};
