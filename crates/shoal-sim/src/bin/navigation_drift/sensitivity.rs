//! Controlled navigation-error contrasts on unmodified truth and sampling tracks.

use core::error::Error;
use core::f32::consts::TAU;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use shoal_environment::Vec2;
use shoal_protocol::FrameError;
use shoal_sim::rng::Rng;

use super::{FIX_S, FLEET, Navigation, Tick, run, run_with};

/// All synthetic velocity biases share this magnitude in meters per second.
const BIAS_SPEED: f32 = 0.15;

/// Make a unit vector without changing its length across directions.
fn heading(angle: f32) -> Vec2 {
    Vec2::new(libm::cosf(angle), libm::sinf(angle))
}

/// Put equal bias magnitudes on exact truth, with aligned or spread directions.
///
/// # Errors
/// Returns a frame error when a broadcast fails.
fn directional(spread: bool, orientation: f32) -> Result<Vec<Tick>, FrameError> {
    run_with(Navigation::Perfect, |glider, time| {
        let angle = if spread {
            (TAU / f32::from(FLEET)).mul_add(f32::from(glider.node.id()), orientation)
        } else {
            orientation
        };
        glider.reported = glider.truth + heading(angle).scale(f32::from(time) * BIAS_SPEED);
    })
}

/// Sample an independent uniform disk error at each hourly fix after launch.
///
/// # Errors
/// Returns a frame error when a broadcast fails.
fn noisy_fix(seed: u64, radius: f32) -> Result<Vec<Tick>, FrameError> {
    let mut rng = Rng::new(seed);
    run_with(Navigation::Hourly, |glider, time| {
        if time != 0 && time.is_multiple_of(FIX_S) {
            let direction = heading(rng.unit() * TAU);
            let distance = libm::sqrtf(rng.unit()) * radius;
            glider.reported = glider.reported + direction.scale(distance);
        }
    })
}

/// Average plume error over available glider estimates only.
fn mean_error(ticks: &[Tick]) -> Option<f32> {
    let mut total = 0.0;
    let mut count = 0_u16;
    for tick in ticks {
        for sample in &tick.samples {
            if let Some(estimate) = sample.estimate {
                total += estimate.distance(tick.center);
                count = count.saturating_add(1);
            }
        }
    }
    (count > 0).then(|| total / f32::from(count))
}

/// Keep unavailable metrics blank rather than calling them zero.
fn meters(value: Option<f32>) -> String {
    value.map_or_else(String::new, |v| format!("{v:.2}"))
}

/// Write one study condition with a fixed simulation start and end.
///
/// # Errors
/// Returns an error when the summary cannot be written.
fn row(out: &mut impl Write, case: &str, seed: u64, ticks: &[Tick]) -> std::io::Result<()> {
    let at_fix = ticks.iter().find(|t| t.seconds == FIX_S);
    let first_fix_nav_error = at_fix.and_then(|t| {
        t.samples
            .iter()
            .map(|p| p.truth.distance(p.reported))
            .max_by(f32::total_cmp)
    });
    let available = ticks
        .iter()
        .flat_map(|t| &t.samples)
        .filter(|p| p.estimate.is_some())
        .count();
    let final_tick = ticks.last();
    writeln!(
        out,
        "{case},{seed},{},{},{},{},{},{available}",
        meters(mean_error(ticks)),
        meters(final_tick.and_then(|t| mean_error(core::slice::from_ref(t)))),
        meters(final_tick.and_then(Tick::disagreement)),
        meters(first_fix_nav_error),
        meters(at_fix.and_then(|t| mean_error(core::slice::from_ref(t)))),
    )
}

/// Write compact metrics without overwriting the reference CSV or replay.
///
/// # Errors
/// Returns an error when a frame or a file cannot be written.
pub(super) fn export() -> Result<(), Box<dyn Error>> {
    let folder = Path::new("output/navigation-drift");
    std::fs::create_dir_all(folder)?;
    let mut file = BufWriter::new(File::create(folder.join("sensitivity.csv"))?);
    writeln!(
        file,
        "case,seed,run_mean_plume_error_m,final_mean_plume_error_m,final_disagreement_m,first_fix_worst_position_error_m,first_fix_mean_plume_error_m,available_estimates"
    )?;
    let frame_io = |e: FrameError| std::io::Error::other(format!("frame: {e:?}"));
    row(
        &mut file,
        "hourly_exact",
        0,
        &run(Navigation::Hourly).map_err(frame_io)?,
    )?;
    for (name, spread, orientation) in [
        ("aligned_east", false, 0.0),
        ("aligned_south", false, -TAU * 0.25),
        ("spread_east", true, 0.0),
        ("spread_south", true, -TAU * 0.25),
    ] {
        row(
            &mut file,
            name,
            0,
            &directional(spread, orientation).map_err(frame_io)?,
        )?;
    }
    for (name, radius) in [("hourly_10m_disk", 10.0), ("hourly_50m_disk", 50.0)] {
        for seed in 1..=32 {
            row(
                &mut file,
                name,
                seed,
                &noisy_fix(seed, radius).map_err(frame_io)?,
            )?;
        }
    }
    file.flush()?;
    Ok(())
}

#[cfg(test)]
#[expect(clippy::missing_panics_doc, reason = "assertions are the test")]
mod tests {
    use super::*;

    #[test]
    fn directional_cases_keep_truth_and_change_only_sample_tags() {
        let aligned = directional(false, 0.0).unwrap();
        let spread = directional(true, 0.0).unwrap();
        for (a, b) in aligned.iter().zip(&spread) {
            assert_eq!(
                (a.seconds, a.center, a.sender),
                (b.seconds, b.center, b.sender),
                "same timeline and plume"
            );
            for (p, q) in a.samples.iter().zip(&b.samples) {
                assert_eq!(
                    (p.truth, p.concentration.to_bits()),
                    (q.truth, q.concentration.to_bits()),
                    "same sampled water"
                );
                assert!(
                    (p.truth.distance(p.reported) - q.truth.distance(q.reported)).abs() < 0.01,
                    "same imposed error magnitude"
                );
            }
        }
        assert_ne!(
            aligned.last(),
            spread.last(),
            "error orientation changes tags"
        );
    }

    #[test]
    fn noisy_fixes_are_seeded_and_bounded() {
        let first = noisy_fix(7, 10.0).unwrap();
        assert_eq!(first, noisy_fix(7, 10.0).unwrap(), "seed fixes the offsets");
        assert_ne!(first, noisy_fix(8, 10.0).unwrap(), "seeds change offsets");
        for tick in first.iter().filter(|t| t.fix && t.seconds != 0) {
            for p in &tick.samples {
                assert!(
                    p.truth.distance(p.reported) <= 10.01,
                    "a fix remains inside the disk"
                );
            }
        }
    }
}
