//! Frame encoding and state exchange for the plume studies.
//!
//! A [`Node`] stores its own [`Picture`] of the fleet and its detections.
//! When the caller gives it a transmit slot, a [`Strategy`] picks which
//! observations to include in a [`Frame`], up to [`MAX_FRAME_BYTES`] bytes.
//! The caller supplies timestamps, sends bytes, and hands received bytes
//! back to the node. This crate does not schedule slots or model delivery.
//! The whale-watch example has a separate command and evidence format.
//!
//! A frame stores positions as horizontal grid cells rather than meters.
//! Decoding a cell gives its center, not the original coordinate:
//!
//! ```
//! use shoal_protocol::Grid;
//!
//! let grid = Grid { size: 10_240.0 };
//! let east_cell = grid.cell(1_010.0);
//! assert_eq!(east_cell, 25);
//! assert_eq!(grid.meters(east_cell), 1_020.0);
//! ```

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
