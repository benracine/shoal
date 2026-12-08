//! Runs the shoal simulation and records it to a Rerun `.rrd` file.
//!
//! The 2D view uses plume-image pixel coordinates, so every world position is
//! divided by `CELL` meters before logging.

use core::error::Error;
use core::time::Duration;
use std::collections::VecDeque;

use shoal_environment::{Environment, Vec2};
use shoal_vehicle::{Mode, Vehicle};

/// Side length of the square domain, meters.
const DOMAIN_M: f32 = 10_000.0;
/// Plume image pixel size, meters. `GRID * CELL` must equal `DOMAIN_M`.
const CELL: f32 = 50.0;
/// Plume image side length, pixels.
const GRID: u16 = 200;
/// Current arrows per domain side.
const ARROWS: u16 = 20;
/// Fleet size.
const VEHICLES: u32 = 12;
/// Through-water vehicle speed, m/s.
const VEHICLE_SPEED: f32 = 0.3;
/// Simulation time step, seconds.
const DT: f32 = 60.0;
/// Number of steps: 12 hours at `DT`.
const STEPS: u32 = 12 * 60;
/// Trail length per vehicle, samples.
const TRAIL_LEN: usize = 60;
/// Log the plume image every this many steps.
const PLUME_EVERY: u32 = 10;
/// Plays the 12-hour run in about 36 seconds.
const PLAYBACK_SPEED: f64 = 1200.0;

/// One trail polyline per vehicle, in view coordinates.
type Trails = Vec<VecDeque<[f32; 2]>>;

/// Boxed so the large `rerun` error type does not bloat every `Result`.
type SimResult = Result<(), Box<dyn Error>>;

/// Deterministic xorshift so every run is reproducible.
#[derive(Debug)]
struct Rng(u64);

impl Rng {
    /// Uniform sample in `[0, 1)` from the top 24 bits of the state.
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "24-bit integers are exactly representable in f32"
    )]
    const fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13_u32;
        self.0 ^= self.0 >> 7_u32;
        self.0 ^= self.0 << 17_u32;
        (self.0 >> 40_u32) as f32 / (1_u64 << 24_u32) as f32
    }
}

/// World meters to plume-image pixel coordinates.
fn to_view(p: Vec2) -> [f32; 2] {
    [p.x / CELL, p.y / CELL]
}

/// Maps a concentration in `[0, 1]` to an RGB pixel.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "float-to-u8 casts saturate; every channel lies in [20, 255] for c in [0, 1]"
)]
#[expect(
    clippy::suboptimal_flops,
    reason = "fused multiply-add would change rounding and the recorded pixels"
)]
fn shade(c: f32) -> [u8; 3] {
    [
        (20.0 + 235.0 * c) as u8,
        (40.0 + 180.0 * c) as u8,
        (90.0 - 60.0 * c) as u8,
    ]
}

/// Rasterizes the plume concentration onto a `GRID x GRID` RGB image.
fn plume_image(env: &Environment) -> rerun::Image {
    let side = usize::from(GRID);
    let mut rgb = Vec::with_capacity(side.saturating_mul(side).saturating_mul(3));
    for row in 0..GRID {
        for col in 0..GRID {
            let p = Vec2::new((f32::from(col) + 0.5) * CELL, (f32::from(row) + 0.5) * CELL);
            rgb.extend(shade(env.concentration(p)));
        }
    }
    rerun::Image::from_rgb24(rgb, [u32::from(GRID); 2])
}

/// Logs the steady current field as a static arrow grid.
///
/// # Errors
///
/// Fails if the recording stream rejects the log call.
fn log_currents(rec: &rerun::RecordingStream, env: &Environment) -> SimResult {
    let step = DOMAIN_M / f32::from(ARROWS);
    let (mut origins, mut vectors) = (Vec::new(), Vec::new());
    for i in 0..ARROWS {
        for j in 0..ARROWS {
            let p = Vec2::new((f32::from(i) + 0.5) * step, (f32::from(j) + 0.5) * step);
            origins.push(to_view(p));
            let v = env.current(p).scale(1_500.0 / CELL);
            vectors.push([v.x, v.y]);
        }
    }
    rec.log_static(
        "ocean/currents",
        &rerun::Arrows2D::from_vectors(vectors)
            .with_origins(origins)
            .with_colors([rerun::Color::from_rgb(120, 160, 200)]),
    )?;
    Ok(())
}

/// Ocean view on the left, metric charts on the right.
fn blueprint() -> rerun::blueprint::Blueprint {
    use rerun::blueprint::{
        Blueprint, Horizontal, Spatial2DView, TimePanel, TimeSeriesView, Vertical,
    };

    let ocean = Spatial2DView::new("Ocean").with_origin("/ocean");
    let charts = Vertical::new([
        TimeSeriesView::new("Concentration per vehicle")
            .with_origin("/metrics/concentration")
            .into(),
        TimeSeriesView::new("Vehicles tracking the plume")
            .with_contents(["+ /metrics/tracking_count"])
            .into(),
    ]);
    Blueprint::new(Horizontal::new([ocean.into(), charts.into()]).with_column_shares([2.0, 1.0]))
        .with_time_panel(
            TimePanel::new()
                .with_timeline("sim_time")
                .with_playback_speed(PLAYBACK_SPEED),
        )
}

/// Seeds the fleet at reproducible random positions and headings.
fn spawn_vehicles(rng: &mut Rng) -> Vec<Vehicle> {
    (0..VEHICLES)
        .map(|id| {
            let pos = Vec2::new(rng.next_f32() * DOMAIN_M, rng.next_f32() * DOMAIN_M);
            let angle = rng.next_f32() * core::f32::consts::TAU;
            Vehicle::new(id, pos, VEHICLE_SPEED, Vec2::new(libm::cosf(angle), libm::sinf(angle)))
        })
        .collect()
}

/// Logs the plume center, vehicles and their trails for the current step.
///
/// # Errors
///
/// Fails if the recording stream rejects a log call.
fn log_ocean(
    rec: &rerun::RecordingStream,
    env: &Environment,
    vehicles: &[Vehicle],
    trails: &mut Trails,
) -> SimResult {
    rec.log(
        "ocean/plume_center",
        &rerun::Points2D::new([to_view(env.plume_center)])
            .with_radii([2.5])
            .with_colors([rerun::Color::from_rgb(255, 60, 60)]),
    )?;

    for (v, trail) in vehicles.iter().zip(trails.iter_mut()) {
        if trail.len() == TRAIL_LEN {
            let _: Option<[f32; 2]> = trail.pop_front();
        }
        trail.push_back(to_view(v.position));
    }

    let colors = vehicles.iter().map(|v| match v.mode {
        Mode::Tracking => rerun::Color::from_rgb(80, 255, 120),
        Mode::Searching => rerun::Color::from_rgb(230, 230, 230),
        Mode::Converging => rerun::Color::from_rgb(120, 180, 255),
    });
    rec.log(
        "ocean/vehicles",
        &rerun::Points2D::new(vehicles.iter().map(|v| to_view(v.position)))
            .with_radii([1.5])
            .with_colors(colors.clone())
            .with_labels(vehicles.iter().map(|v| format!("v{}", v.id))),
    )?;
    rec.log(
        "ocean/trails",
        &rerun::LineStrips2D::new(trails.iter().map(|t| t.iter().copied().collect::<Vec<_>>()))
            .with_radii([0.3])
            .with_colors(colors),
    )?;
    Ok(())
}

/// Logs the scalar time series for the current step.
///
/// # Errors
///
/// Fails if the tracking count overflows `u32` or a log call is rejected.
fn log_metrics(rec: &rerun::RecordingStream, env: &Environment, vehicles: &[Vehicle]) -> SimResult {
    let tracking = vehicles.iter().filter(|v| v.mode == Mode::Tracking).count();
    rec.log(
        "metrics/tracking_count",
        &rerun::Scalars::single(f64::from(u32::try_from(tracking)?)),
    )?;
    rec.log(
        "metrics/plume_sigma_m",
        &rerun::Scalars::single(f64::from(env.plume_sigma)),
    )?;
    for v in vehicles {
        rec.log(
            format!("metrics/concentration/v{}", v.id),
            &rerun::Scalars::single(f64::from(v.reading)),
        )?;
    }
    Ok(())
}

/// Simulates the 12-hour scenario and writes it to `shoal.rrd`.
///
/// # Errors
///
/// Fails if the file cannot be written or the simulation clock is invalid.
fn main() -> SimResult {
    let rec = rerun::RecordingStreamBuilder::new("shoal")
        .with_blueprint(blueprint())
        .save("shoal.rrd")?;

    let mut env = Environment::new(DOMAIN_M);
    let mut rng = Rng(0x5eed_cafe_f00d_d00d);
    let mut vehicles = spawn_vehicles(&mut rng);
    let mut trails: Trails = vec![VecDeque::with_capacity(TRAIL_LEN); vehicles.len()];

    log_currents(&rec, &env)?;

    for step in 0..=STEPS {
        rec.set_time("sim_time", Duration::try_from_secs_f32(env.time)?);
        if step % PLUME_EVERY == 0 {
            rec.log("ocean/plume", &plume_image(&env))?;
        }
        log_ocean(&rec, &env, &vehicles, &mut trails)?;
        log_metrics(&rec, &env, &vehicles)?;
        env.step(DT);
        for v in &mut vehicles {
            v.step(&env, DT, None);
        }
    }

    #[expect(clippy::print_stdout, reason = "the binary's one-line run summary")]
    {
        println!("wrote shoal.rrd ({STEPS} steps, {VEHICLES} vehicles)");
    }
    Ok(())
}

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{CELL, DOMAIN_M, GRID, Rng, shade};

    #[test]
    fn grid_covers_domain() {
        assert!(
            f32::from(GRID).mul_add(CELL, -DOMAIN_M).abs() <= f32::EPSILON,
            "GRID * CELL must equal DOMAIN_M"
        );
    }

    #[test]
    fn shade_endpoints() {
        assert_eq!(shade(0.0), [20, 40, 90], "background color");
        assert_eq!(shade(1.0), [255, 220, 30], "peak color");
    }

    #[test]
    fn rng_is_unit_interval_and_deterministic() {
        let (mut a, mut b) = (Rng(1), Rng(1));
        for _ in 0_u32..1_000 {
            let x = a.next_f32();
            assert!((0.0..1.0).contains(&x), "sample {x} outside [0, 1)");
            assert_eq!(
                x.to_bits(),
                b.next_f32().to_bits(),
                "same seed, same sequence"
            );
        }
    }
}
