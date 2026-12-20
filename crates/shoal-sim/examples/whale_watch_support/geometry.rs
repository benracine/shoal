//! A deterministic direct-path geometry control, with no acoustic claims.

#![expect(
    clippy::redundant_pub_crate,
    reason = "the private example module exposes only its contact predicate to the parent"
)]

/// Local coordinates in meters; depth is positive down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    /// East of the local origin.
    east: f64,
    /// North of the local origin.
    north: f64,
    /// Depth below the local surface.
    depth: f64,
}

/// A finite ridge with a flat crown and vertical sides.
#[derive(Clone, Copy, Debug)]
struct Ridge {
    /// East bounds in local meters.
    east: (f64, f64),
    /// North bounds in local meters.
    north: (f64, f64),
    /// Depth at which the terrain begins.
    crown_depth: f64,
}

/// Clip the fraction along a segment to one closed coordinate interval.
fn crossing(start: f64, end: f64, bounds: (f64, f64)) -> Option<(f64, f64)> {
    let delta = end - start;
    if delta == 0.0_f64 {
        return (bounds.0..=bounds.1)
            .contains(&start)
            .then_some((0.0_f64, 1.0_f64));
    }
    let first = (bounds.0 - start) / delta;
    let last = (bounds.1 - start) / delta;
    Some((first.min(last).max(0.0_f64), first.max(last).min(1.0_f64)))
}

impl Ridge {
    /// Whether the closed direct segment intersects the ridge.
    fn blocks(self, a: Point, b: Point) -> bool {
        let Some((east_in, east_out)) = crossing(a.east, b.east, self.east) else {
            return false;
        };
        let Some((north_in, north_out)) = crossing(a.north, b.north, self.north) else {
            return false;
        };
        let enter = east_in.max(north_in);
        let exit = east_out.min(north_out);
        let depth_at = |t| (b.depth - a.depth).mul_add(t, a.depth);
        enter <= exit && depth_at(enter).max(depth_at(exit)) >= self.crown_depth
    }
}

/// Synthetic obstacle, not measured bathymetry.
const RIDGE: Ridge = Ridge {
    east: (400.0_f64, 470.0_f64),
    north: (-200.0_f64, 200.0_f64),
    crown_depth: 65.0_f64,
};

/// Triangle-wave dive, at the same phase for both depth treatments.
fn position(node: u8, second: u32, listener_offset_m: f64) -> Point {
    let phase = second.rem_euclid(1_200);
    let dive = f64::from(phase.min(1_200_u32.saturating_sub(phase))) / 600.0_f64;
    let drift = 0.015_f64 * f64::from(second);
    let (east, north, depth) = match node {
        0 => (0.0_f64, 0.0_f64, 35.0_f64),
        1 => (
            620.0_f64 + drift,
            20.0_f64,
            12.0_f64.mul_add(dive, 43.0_f64),
        ),
        2 => (
            335.0_f64 + drift,
            -360.0_f64,
            18.0_f64.mul_add(dive, 50.0_f64),
        ),
        _ => (
            810.0_f64 + drift,
            25.0_f64,
            60.0_f64.mul_add(dive, 45.0_f64) + listener_offset_m,
        ),
    };
    Point { east, north, depth }
}

/// A clear direct segment is the only modeled opportunity.
pub(crate) fn permits(from: u8, to: u8, second: u32, listener_offset_m: f64) -> bool {
    !RIDGE.blocks(
        position(from, second, listener_offset_m),
        position(to, second, listener_offset_m),
    )
}

#[cfg(test)]
mod tests {
    use super::{Point, RIDGE, permits, position};

    /// Change only depth and check the direct and alternate paths.
    ///
    /// # Panics
    /// Panics if the contact geometry does not match the fixture.
    #[test]
    fn identical_map_tracks_can_have_different_contacts() {
        let shallow = position(3, 300, 0.0_f64);
        let deeper = position(3, 300, 55.0_f64);
        assert_eq!(
            (shallow.east.to_bits(), shallow.north.to_bits()),
            (deeper.east.to_bits(), deeper.north.to_bits())
        );
        assert!(permits(3, 0, 300, 0.0_f64));
        assert!(!permits(3, 0, 300, 55.0_f64));
        assert!(permits(3, 1, 300, 55.0_f64));
        assert!(permits(1, 0, 300, 55.0_f64));
        assert_eq!(permits(3, 0, 300, 55.0_f64), permits(0, 3, 300, 55.0_f64));
    }

    /// Treat the closed crown as solid, but allow paths around its edge.
    ///
    /// # Panics
    /// Panics if the contact geometry does not match the fixture.
    #[test]
    fn crest_tangency_blocks_but_a_path_around_the_end_is_clear() {
        let start = Point {
            east: 0.0_f64,
            north: 200.0_f64,
            depth: 65.0_f64,
        };
        let end = Point {
            east: 800.0_f64,
            ..start
        };
        assert!(RIDGE.blocks(start, end));
        assert!(RIDGE.blocks(end, start));
        assert!(!RIDGE.blocks(
            Point {
                north: 201.0_f64,
                ..start
            },
            Point {
                north: 201.0_f64,
                ..end
            }
        ));
        assert!(!RIDGE.blocks(
            Point {
                depth: 64.0_f64,
                ..start
            },
            Point {
                depth: 64.0_f64,
                ..end
            }
        ));
    }
}
