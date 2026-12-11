//! Matched samples along two analytic control paths, not the published fleet tracks.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use shoal_environment::Vec2;

use super::{EAST, END_S, Tick, output};

/// Prescribed ground speed, meters per second; no vehicle or control model.
const SPEED: f32 = 0.3;
/// East coordinate of the common west endpoint, meters.
const START_X: f32 = 5_750.0;

/// Two virtual observers cross the same line in opposite directions.
#[derive(Clone, Copy)]
enum Track {
    /// Starts west, moving east.
    Eastbound,
    /// Starts east, moving west.
    Westbound,
}

impl Track {
    /// Evaluate both tracks once at every existing tracer snapshot.
    const ALL: [Self; 2] = [Self::Eastbound, Self::Westbound];

    /// CSV identifier.
    const fn name(self) -> &'static str {
        match self {
            Self::Eastbound => "eastbound",
            Self::Westbound => "westbound",
        }
    }

    /// Position uses only time and the fixed ground track, never concentration.
    fn position(self, seconds: u16) -> Vec2 {
        let travel_s = match self {
            Self::Eastbound => seconds,
            Self::Westbound => END_S.saturating_sub(seconds),
        };
        Vec2::new(SPEED.mul_add(f32::from(travel_s), START_X), EAST.y)
    }
}

/// Write both histories at exactly the same prescribed positions and times.
///
/// # Errors
/// Returns an I/O error if the CSV cannot be written.
pub(super) fn csv(ticks: &[Tick], path: &Path) -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "seconds,track,x_m,y_m,old_mg_m2,new_mg_m2,retained_mg_m2,reset_mg_m2"
    )?;
    for tick in ticks {
        for track in Track::ALL {
            let position = track.position(tick.seconds);
            let split = tick.concentration(position).map(output::mg_per_m2);
            writeln!(
                out,
                "{},{},{:.2},{:.2},{:.6},{:.6},{:.6},{:.6}",
                tick.seconds,
                track.name(),
                position.x,
                position.y,
                split.west,
                split.east,
                split.total(),
                split.reset(tick.active),
            )?;
        }
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::{SPEED, Track};
    use crate::{STEP_S, SWITCH_S, output, run};

    /// Paired samples agree before the switch, then differ only by old material.
    /// @relation(R5.3, scope=function)
    ///
    /// # Panics
    /// Panics when the matched histories or tracks differ unexpectedly.
    #[test]
    fn paired_tracks_sample_the_same_new_material() {
        let ticks = run();
        let mut excess = 0.0_f32;
        for track in Track::ALL {
            let first = track.position(0);
            let step = track.position(STEP_S).distance(first);
            assert!(
                SPEED.mul_add(-f32::from(STEP_S), step).abs() < 0.01,
                "prescribed sampling locations are one fixed step apart"
            );
        }
        let samples = Track::ALL
            .into_iter()
            .flat_map(|track| ticks.iter().map(move |tick| (track, tick)));
        for (track, tick) in samples {
            let at_track = tick
                .concentration(track.position(tick.seconds))
                .map(output::mg_per_m2);
            let reset = at_track.reset(tick.active);
            if tick.seconds < SWITCH_S {
                assert_eq!(
                    reset.to_bits(),
                    at_track.total().to_bits(),
                    "same before switch"
                );
            } else {
                assert_eq!(
                    reset.to_bits(),
                    at_track.east.to_bits(),
                    "same new contribution"
                );
                assert!(
                    ((at_track.total() - reset) - at_track.west).abs() < 0.001,
                    "only old material is removed"
                );
                excess = excess.max(at_track.west);
            }
        }
        assert!(
            excess > 1.0,
            "the chosen transect encounters measurable modeled carryover"
        );
    }
}
