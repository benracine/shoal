//! CSV and Rerun views for the navigation comparison.

use core::error::Error;
use core::time::Duration;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use rerun::blueprint::{Blueprint, Horizontal, Spatial2DView, TimePanel, TimeSeriesView, Vertical};
use shoal_environment::Vec2;

use super::{Navigation, Sample, Tick};

/// Keep empty values distinct from zero on export.
fn meters(value: Option<f32>) -> String {
    value.map_or_else(String::new, |x| format!("{x:.2}"))
}

/// Write one row per glider and sample time.
///
/// # Errors
/// Returns an I/O error if the CSV cannot be written.
pub(super) fn csv(runs: &[(Navigation, Vec<Tick>)], path: &Path) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    writeln!(
        file,
        "navigation,seconds,fix,sender,glider,true_east_m,true_north_m,reported_east_m,reported_north_m,position_error_m,concentration,true_plume_east_m,true_plume_north_m,estimated_plume_east_m,estimated_plume_north_m,plume_error_m,disagreement_m"
    )?;
    for (nav, trace) in runs {
        for tick in trace {
            for sample in &tick.samples {
                row(&mut file, *nav, tick, *sample)?;
            }
        }
    }
    file.flush()
}

/// Write one sample row, using blank fields for an unavailable estimate.
///
/// # Errors
/// Returns an I/O error if the row cannot be written.
fn row(out: &mut impl Write, nav: Navigation, tick: &Tick, p: Sample) -> std::io::Result<()> {
    writeln!(
        out,
        "{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.6},{:.2},{:.2},{},{},{},{}",
        nav.name(),
        tick.seconds,
        tick.fix,
        tick.sender,
        p.id,
        p.truth.x,
        p.truth.y,
        p.reported.x,
        p.reported.y,
        p.truth.distance(p.reported),
        p.concentration,
        tick.center.x,
        tick.center.y,
        meters(p.estimate.map(|e| e.x)),
        meters(p.estimate.map(|e| e.y)),
        meters(p.estimate.map(|e| e.distance(tick.center))),
        meters(tick.disagreement()),
    )
}

/// Put the two kinds of error and agreement next to the position map.
fn blueprint() -> Blueprint {
    let views = Vertical::new([
        TimeSeriesView::new("Worst position error (m)")
            .with_origin("/metrics/position_error")
            .into(),
        TimeSeriesView::new("Mean plume error (m)")
            .with_origin("/metrics/plume_error")
            .into(),
        TimeSeriesView::new("Maximum distance between estimates (m)")
            .with_origin("/metrics/disagreement")
            .into(),
    ]);
    Blueprint::new(Horizontal::new([
        Spatial2DView::new("Hourly GPS: true and reported positions")
            .with_origin("/map")
            .into(),
        views.into(),
    ]))
    .with_time_panel(
        TimePanel::new()
            .with_timeline("sim_time")
            .with_playback_speed(160.0),
    )
}

/// Translate north-up map coordinates into Rerun’s image coordinates.
const fn xy(point: Vec2) -> [f32; 2] {
    [point.x, -point.y]
}

/// Draw the sampled gliders and each offset from true to reported position.
///
/// # Errors
/// Returns an error if Rerun rejects a log call.
fn map(rec: &rerun::RecordingStream, tick: &Tick) -> Result<(), Box<dyn Error>> {
    let position_labels = tick.samples.iter().map(|p| format!("G{} true", p.id));
    let report_labels = tick.samples.iter().map(|p| format!("G{} reported", p.id));
    rec.log(
        "map/plume_center",
        &rerun::Points2D::new([xy(tick.center)])
            .with_colors([rerun::Color::from_rgb(144, 249, 160)])
            .with_labels(["True plume center"])
            .with_radii([40.0]),
    )?;
    rec.log(
        "map/true_positions",
        &rerun::Points2D::new(tick.samples.iter().map(|p| xy(p.truth)))
            .with_colors([rerun::Color::from_rgb(102, 215, 245)])
            .with_labels(position_labels)
            .with_radii([32.0]),
    )?;
    rec.log(
        "map/reported_positions",
        &rerun::Points2D::new(tick.samples.iter().map(|p| xy(p.reported)))
            .with_colors([rerun::Color::from_rgb(255, 165, 90)])
            .with_labels(report_labels)
            .with_radii([32.0]),
    )?;
    rec.log(
        "map/position_offsets",
        &rerun::Arrows2D::from_vectors(tick.samples.iter().map(|p| xy(p.reported - p.truth)))
            .with_origins(tick.samples.iter().map(|p| xy(p.truth)))
            .with_colors([rerun::Color::from_rgb(255, 165, 90)]),
    )?;
    rec.log(
        "map/plume_estimates",
        &rerun::Points2D::new(tick.samples.iter().filter_map(|p| p.estimate).map(xy))
            .with_colors([rerun::Color::from_rgb(236, 216, 128)])
            .with_radii([55.0]),
    )?;
    Ok(())
}

/// Arithmetic mean over gliders that have an estimate.
fn plume_error(tick: &Tick) -> Option<f64> {
    let errors = tick
        .samples
        .iter()
        .filter_map(|p| p.estimate)
        .map(|e| f64::from(e.distance(tick.center)));
    let (sum, count) = errors.fold((0.0_f64, 0_u8), |(sum, count), error| {
        (sum + error, count.saturating_add(1))
    });
    if count == 0 {
        None
    } else {
        Some(sum / f64::from(count))
    }
}

/// The three measurements that have a time series (distances in meters).
const METRICS: [&str; 3] = ["position_error", "plume_error", "disagreement"];

/// Use the same legend and colors for each navigation condition in every plot.
///
/// # Errors
/// Returns an error if Rerun rejects a static log call.
fn style(rec: &rerun::RecordingStream, nav: Navigation) -> Result<(), Box<dyn Error>> {
    let (label, (r, g, b)) = match nav {
        Navigation::Perfect => ("Perfect position", (120_u8, 213_u8, 244_u8)),
        Navigation::LaunchOnly => ("Launch fix only", (255_u8, 157_u8, 103_u8)),
        Navigation::Hourly => ("Hourly fixes", (174_u8, 235_u8, 143_u8)),
    };
    for metric in METRICS {
        rec.log_static(
            format!("metrics/{metric}/{}", nav.name()),
            &rerun::SeriesLines::new()
                .with_colors([rerun::Color::from_rgb(r, g, b)])
                .with_names([label]),
        )?;
    }
    Ok(())
}

/// Log one value per series; absent estimates are not plotted as zero.
///
/// # Errors
/// Returns an error if Rerun rejects a log call.
fn metrics(
    rec: &rerun::RecordingStream,
    nav: Navigation,
    tick: &Tick,
) -> Result<(), Box<dyn Error>> {
    let worst_position = tick
        .samples
        .iter()
        .map(|p| p.truth.distance(p.reported))
        .reduce(f32::max);
    let values = [
        worst_position.map(f64::from),
        plume_error(tick),
        tick.disagreement().map(f64::from),
    ];
    for (metric, value) in METRICS.into_iter().zip(values) {
        if let Some(value) = value {
            rec.log(
                format!("metrics/{metric}/{}", nav.name()),
                &rerun::Scalars::single(value),
            )?;
        }
    }
    Ok(())
}

/// Record all cases on one common timeline with a ready-to-view layout.
///
/// # Errors
/// Returns an error if the recording cannot be saved or Rerun rejects a log call.
pub(super) fn record(runs: &[(Navigation, Vec<Tick>)], path: &Path) -> Result<(), Box<dyn Error>> {
    let rec = rerun::RecordingStreamBuilder::new("shoal-navigation-drift")
        .with_blueprint(blueprint())
        .save(path)?;
    for (nav, trace) in runs {
        style(&rec, *nav)?;
        for tick in trace {
            rec.set_time("sim_time", Duration::from_secs(u64::from(tick.seconds)));
            metrics(&rec, *nav, tick)?;
            if *nav == Navigation::Hourly {
                map(&rec, tick)?;
            }
        }
    }
    Ok(())
}
