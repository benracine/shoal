//! Quantization between the physical world and the one-byte wire fields.

/// Cells per domain side: one byte per coordinate.
const CELLS: f32 = 256.0;
/// Level steps per natural-log unit of concentration.
const LEVEL_SCALE: f32 = 32.0;

/// Maps meters in a square domain to one-byte cells and back. A 10 km
/// domain gives 39 m cells, far finer than a kilometers-wide plume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// Side length of the square domain, meters.
    pub size: f32,
}

impl Grid {
    /// The cell holding `meters`, clamped to the domain.
    #[must_use]
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is clamped to [0, 255] first"
    )]
    pub fn cell(self, meters: f32) -> u8 {
        (meters / self.size * CELLS).floor().clamp(0.0, 255.0) as u8
    }

    /// The center of `cell`, meters.
    #[must_use]
    pub fn meters(self, cell: u8) -> f32 {
        (f32::from(cell) + 0.5) * self.size / CELLS
    }
}

/// Concentration in `(0, 1]` to a one-byte log-scale level: 0 is the peak
/// and 255 is about 3.4e-4, below the detection threshold.
#[must_use]
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to [0, 255] first"
)]
pub fn level(concentration: f32) -> u8 {
    if concentration <= 0.0 {
        return u8::MAX;
    }
    (-libm::logf(concentration) * LEVEL_SCALE)
        .round()
        .clamp(0.0, 255.0) as u8
}

/// The concentration a level stands for.
#[must_use]
pub fn concentration(level: u8) -> f32 {
    libm::expf(-f32::from(level) / LEVEL_SCALE)
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{Grid, concentration, level};

    #[test]
    fn grid_round_trips_within_half_a_cell() {
        let g = Grid { size: 10_000.0 };
        for m in [0.0_f32, 19.0, 5_000.0, 9_999.0] {
            let back = g.meters(g.cell(m));
            assert!((back - m).abs() <= 10_000.0 / 256.0, "{m} -> {back}");
        }
        assert_eq!(g.cell(-5.0), 0, "clamps below");
        assert_eq!(g.cell(20_000.0), 255, "clamps above");
    }

    #[test]
    fn level_round_trips_within_two_percent() {
        for c in [1.0_f32, 0.5, 0.1, 0.01, 0.001] {
            let back = concentration(level(c));
            assert!((back / c - 1.0).abs() < 0.02, "{c} -> {back}");
        }
        assert_eq!(level(0.0), 255, "no signal is the floor");
    }
}
