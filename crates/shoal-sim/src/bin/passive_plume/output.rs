//! Fixed-probe data and matched Rerun maps for the passive tracer.

use core::time::Duration;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use rerun::blueprint::{Blueprint, Horizontal, Spatial2DView, TimePanel, TimeSeriesView, Vertical};
use shoal_environment::Vec2;
use uom::si::areal_mass_density::kilogram_per_square_meter;
use uom::si::f32::ArealMassDensity;
use uom::si::mass::kilogram;

use super::{EAST, MIDDLE, Source, Tick, WEST};

/// Convert a source total to report units; doing this before adding the two
/// source totals preserves the existing single-precision rounding.
pub(super) fn mg_per_m2(density: ArealMassDensity) -> f32 {
    density.get::<kilogram_per_square_meter>() * 1_000_000.0
}

/// Pixels per side.
const GRID: u16 = 68;
/// Meters per pixel in the 2.72-kilometer square map.
const CELL_M: f32 = 40.0;
/// West edge of the visible square.
const LEFT_M: f32 = 5_020.0;
/// North edge of the visible square.
const TOP_M: f32 = 6_250.0;
/// Half-response concentration for the common color curve, milligrams per square meter.
const COLOR_SCALE: f32 = 220.0;

/// Write both comparisons at the midpoint plus old release density at the west probe.
///
/// # Errors
/// Returns an error if the CSV cannot be written.
pub(super) fn csv(ticks: &[Tick], path: &Path) -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "seconds,source_x_m,source_y_m,old_mass_kg,new_mass_kg,retained_mass_kg,reset_mass_kg,midpoint_old_mg_m2,midpoint_new_mg_m2,midpoint_retained_mg_m2,midpoint_reset_mg_m2,west_probe_old_mg_m2"
    )?;
    for tick in ticks {
        let mass = tick.mass().map(|m| m.get::<kilogram>());
        let at_midpoint = tick.concentration(MIDDLE).map(mg_per_m2);
        let at_west = tick.concentration(WEST).map(mg_per_m2);
        let source = tick.active.location();
        writeln!(
            out,
            "{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.6},{:.6},{:.6},{:.6},{:.6}",
            tick.seconds,
            source.x,
            source.y,
            mass.west,
            mass.east,
            mass.total(),
            mass.reset(tick.active),
            at_midpoint.west,
            at_midpoint.east,
            at_midpoint.total(),
            at_midpoint.reset(tick.active),
            at_west.west,
        )?;
    }
    out.flush()
}

/// Side-by-side maps and charts, all following one clock.
fn blueprint() -> Blueprint {
    let maps = Horizontal::new([
        Spatial2DView::new("Earlier releases stay in the water")
            .with_origin("/retained")
            .into(),
        Spatial2DView::new("Earlier releases disappear at the switch")
            .with_origin("/reset")
            .into(),
    ]);
    let charts = Horizontal::new([
        TimeSeriesView::new("Tracer mass (kg)")
            .with_origin("/metrics/mass")
            .into(),
        TimeSeriesView::new("Midpoint concentration (mg/m²)")
            .with_origin("/metrics/midpoint")
            .into(),
    ]);
    Blueprint::new(Vertical::new([maps.into(), charts.into()]).with_row_shares([2.0, 1.0]))
        .with_time_panel(
            TimePanel::new()
                .with_timeline("sim_time")
                .with_playback_speed(100.0),
        )
}

/// Convert a physical position to pixels with north up.
fn point_on_map(point: Vec2) -> [f32; 2] {
    [(point.x - LEFT_M) / CELL_M, (TOP_M - point.y) / CELL_M]
}

/// Tint the two releases independently; allow both colors where they overlap.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamp channels before converting to the image's byte format"
)]
fn shade(west: f32, east: f32) -> [u8; 3] {
    let cool = libm::sqrtf(west / (west + COLOR_SCALE));
    let warm = libm::sqrtf(east / (east + COLOR_SCALE));
    [
        10.0_f32
            .mul_add(cool, 225.0_f32.mul_add(warm, 10.0))
            .min(255.0) as u8,
        185.0_f32
            .mul_add(cool, 110.0_f32.mul_add(warm, 23.0))
            .min(255.0) as u8,
        175.0_f32
            .mul_add(cool, 50.0_f32.mul_add(warm, 38.0))
            .min(255.0) as u8,
    ]
}

/// Build the two RGB maps from the same concentration samples.
fn maps(tick: &Tick) -> (rerun::Image, rerun::Image) {
    let mut retained = Vec::new();
    let mut reset = Vec::new();
    for row in 0..GRID {
        for col in 0..GRID {
            let p = Vec2::new(
                (f32::from(col) + 0.5).mul_add(CELL_M, LEFT_M),
                (f32::from(row) + 0.5).mul_add(-CELL_M, TOP_M),
            );
            let c = tick.concentration(p).map(mg_per_m2);
            retained.extend(shade(c.west, c.east));
            let pixel = match tick.active {
                Source::West => shade(c.west, 0.0),
                Source::East => shade(0.0, c.east),
            };
            reset.extend(pixel);
        }
    }
    (
        rerun::Image::from_rgb24(retained, [u32::from(GRID); 2]),
        rerun::Image::from_rgb24(reset, [u32::from(GRID); 2]),
    )
}

/// Log the common source and probe positions on both maps.
///
/// # Errors
/// Returns an error if the viewer rejects a log call.
fn log_maps(
    rec: &rerun::RecordingStream,
    tick: &Tick,
) -> Result<(), Box<rerun::RecordingStreamError>> {
    let (retained, reset) = maps(tick);
    for (path, image) in [("retained", retained), ("reset", reset)] {
        rec.log(format!("{path}/concentration"), &image)?;
        rec.log(
            format!("{path}/source"),
            &rerun::Points2D::new([point_on_map(tick.active.location())])
                .with_radii([0.6])
                .with_draw_order(10_f32)
                .with_colors([rerun::Color::from_rgb(248, 242, 200)])
                .with_labels(["Source"]),
        )?;
        rec.log(
            format!("{path}/probe"),
            &rerun::Points2D::new([point_on_map(MIDDLE)])
                .with_radii([0.4])
                .with_draw_order(9_f32)
                .with_colors([rerun::Color::from_rgb(220, 234, 244)])
                .with_labels(["Probe"]),
        )?;
        rec.log(
            format!("{path}/source_sites"),
            &rerun::Points2D::new([point_on_map(WEST), point_on_map(EAST)])
                .with_radii([0.3])
                .with_draw_order(8_f32)
                .with_colors([rerun::Color::from_rgb(204, 216, 225)]),
        )?;
    }
    Ok(())
}

/// Stable styles show the same condition with the same color in each plot.
///
/// # Errors
/// Returns an error if the viewer rejects a static log call.
fn log_styles(rec: &rerun::RecordingStream) -> Result<(), Box<rerun::RecordingStreamError>> {
    let lines = [
        (
            "history",
            "Retained total",
            rerun::Color::from_rgb(165, 231, 158),
        ),
        ("reset", "Reset total", rerun::Color::from_rgb(255, 169, 87)),
        (
            "old",
            "Earlier release only",
            rerun::Color::from_rgb(82, 209, 214),
        ),
    ];
    for metric in ["mass", "midpoint"] {
        for (id, label, color) in lines {
            rec.log_static(
                format!("metrics/{metric}/{id}"),
                &rerun::SeriesLines::new()
                    .with_colors([color])
                    .with_names([label]),
            )?;
        }
    }
    Ok(())
}

/// Write time series for each comparison and the surviving old contribution.
///
/// # Errors
/// Returns an error if the viewer rejects a log call.
fn log_values(
    rec: &rerun::RecordingStream,
    tick: &Tick,
) -> Result<(), Box<rerun::RecordingStreamError>> {
    let quantities = [
        ("mass", tick.mass().map(|m| m.get::<kilogram>())),
        ("midpoint", tick.concentration(MIDDLE).map(mg_per_m2)),
    ];
    for (name, split) in quantities {
        let values = [
            ("history", split.total()),
            ("reset", split.reset(tick.active)),
            ("old", split.west),
        ];
        for (id, value) in values {
            rec.log(
                format!("metrics/{name}/{id}"),
                &rerun::Scalars::single(f64::from(value)),
            )?;
        }
    }
    Ok(())
}

/// Write the replay with its blueprint.
///
/// # Errors
/// Returns an error if the recording cannot be saved or the viewer rejects a log call.
pub(super) fn record(ticks: &[Tick], path: &Path) -> Result<(), Box<rerun::RecordingStreamError>> {
    let rec = rerun::RecordingStreamBuilder::new("shoal-passive-plume")
        .with_blueprint(blueprint())
        .save(path)?;
    log_styles(&rec)?;
    for tick in ticks {
        rec.set_time("sim_time", Duration::from_secs(u64::from(tick.seconds)));
        log_maps(&rec, tick)?;
        log_values(&rec, tick)?;
    }
    Ok(())
}
