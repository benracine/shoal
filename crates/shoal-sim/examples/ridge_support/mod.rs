//! Small domain types for the ridge-only controlled replay.

#![expect(
    clippy::redundant_pub_crate,
    reason = "the example module is private and the parent uses its types"
)]
use core::num::NonZeroU16;
use serde::Serialize;

/// Cross-section east and positive-down depth, in whole meters.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct Point(
    /// East coordinate in meters.
    pub(super) i16,
    /// Positive-down depth in meters.
    pub(super) u16,
);

/// Ridge foot, crest and foot, in order. The profile extends north–south.
pub(super) const PROFILE: [Point; 3] = [Point(450, 300), Point(550, 90), Point(650, 300)];

/// Competing seabed conditions in the paired runs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Bottom {
    /// Synthetic triangular ridge.
    Ridge,
    /// Same base depth, with the ridge removed.
    Flat,
}

impl Bottom {
    /// Intersections, including grazing touches, obstruct the straight acoustic path.
    pub(super) fn obstructs(self, a: Point, b: Point) -> bool {
        let [left, crest, right] = PROFILE;
        if self == Self::Flat {
            return a.1 >= left.1 || b.1 >= left.1;
        }
        if under(a) || under(b) {
            return true;
        }
        let (west, east) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        [left, crest, right]
            .into_iter()
            .any(|knot| crosses(west, east, knot))
    }
}

/// Check endpoint clearance against the linear slope at this easting.
fn under(point: Point) -> bool {
    let [left, crest, right] = PROFILE;
    if point.0 <= left.0 || point.0 >= right.0 {
        return point.1 >= left.1;
    }
    let (a, b) = if point.0 < crest.0 {
        (left, crest)
    } else {
        (crest, right)
    };
    depth_at(a, b, point.0, point.1).is_ge()
}

/// Test ray clearance at a terrain vertex. The differences are linear between vertices.
fn crosses(west: Point, east: Point, knot: Point) -> bool {
    west.0 < knot.0 && knot.0 < east.0 && depth_at(west, east, knot.0, knot.1).is_le()
}

/// Compares the given depth with the line's depth at an interior easting without rounding.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "whole-meter i16/u16 inputs widen to i64 before bounded products"
)]
fn depth_at(a: Point, b: Point, east: i16, depth: u16) -> core::cmp::Ordering {
    let left = i64::from(east) - i64::from(a.0);
    let right = i64::from(b.0) - i64::from(east);
    (i64::from(depth) * (left + right)).cmp(&(right * i64::from(a.1) + left * i64::from(b.1)))
}

/// Shore command copied unmodified by peer relays.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct Command {
    /// Monotonically assigned identifier, unique within the run.
    pub(super) id: u16,
    /// New sample interval in seconds.
    pub(super) interval_s: NonZeroU16,
}

/// Locally applied state is distinct from what a peer or shore has heard.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Application {
    /// Most recent applied command.
    pub(super) command: Option<Command>,
}

impl Application {
    /// Accepts a newer command at most once.
    pub(super) fn apply(&mut self, incoming: Command) -> bool {
        if self.command.is_some_and(|prior| incoming.id <= prior.id) {
            return false;
        }
        self.command = Some(incoming);
        true
    }
}

/// Status from the origin, using its source time.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct Status {
    /// Simulation time at report formation, in milliseconds.
    pub(super) source_ms: u32,
    /// Identifier actually applied by the reporting node.
    pub(super) applied_id: Option<u16>,
}
