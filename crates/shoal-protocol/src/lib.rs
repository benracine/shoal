//! Sans-IO sync protocol for a fleet that can barely talk.
//!
//! Each vehicle runs a [`Node`]: it keeps its own [`Picture`] of the plume,
//! composes one [`Frame`] of at most [`MAX_FRAME_BYTES`] when its slot
//! comes, and merges whatever frames reach it. A [`Strategy`] chooses which
//! observations go in each frame. Nothing here touches clocks, sockets, or
//! randomness: the caller passes in the time and the bytes.

mod codec;
mod node;
mod picture;
mod quant;
mod strategy;

pub use codec::{Frame, FrameError, MAX_FRAME_BYTES, MAX_OBS, crc16};
pub use node::{HORIZON_S, INFORMED_MINORITY_BOOST, MEMORY_S, Node, informed_minority_boost};
pub use picture::{Obs, ObsKey, Picture, Stamp, Status, VehicleId};
pub use quant::{Grid, concentration, level};
pub use strategy::Strategy;
