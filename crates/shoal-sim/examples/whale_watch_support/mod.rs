//! Internals of the experimental whale-watch recorder.

pub(super) mod evidence;
#[expect(
    clippy::redundant_pub_crate,
    reason = "the private example exports its Rerun writer to its parent"
)]
pub(super) mod rrd;
mod rrd_scene;
