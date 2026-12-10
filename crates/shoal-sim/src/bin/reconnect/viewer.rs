//! One elapsed-time cursor for the two existing reconnect replays.

use core::error::Error;
use core::time::Duration;
use std::path::Path;

use rerun::blueprint::{
    Blueprint, BlueprintPanel, Horizontal, SelectionPanel, Spatial2DView, TimePanel,
    TimeSeriesView, Vertical,
};
use rerun::external::re_sdk_types::blueprint::archetypes::ScalarAxis;
use rerun::external::re_sdk_types::blueprint::components::PanelState;
use rerun::external::re_sdk_types::components::Range1D;
use shoal_environment::Vec2;
use shoal_sim::{Outcome, Run, Tick, Transmission};

use super::{Loss, RECOVERY_M, group};

/// Same timeline for both loss patterns and both charts.
const TIMELINE: &str = "elapsed";

/// Choose the name and line color of a loss pattern.
fn appearance(loss: Loss) -> (&'static str, rerun::Color) {
    match loss {
        Loss::Partition => ("Fleet split", rerun::Color::from_rgb(255, 172, 99)),
        Loss::Independent => ("Scattered loss", rerun::Color::from_rgb(110, 209, 247)),
    }
}

/// Open both maps and the supporting evidence without manual setup.
fn blueprint() -> Blueprint {
    let maps = Horizontal::new([
        Spatial2DView::new("Fleet split")
            .with_origin("/maps/partition")
            .into(),
        Spatial2DView::new("Scattered loss")
            .with_origin("/maps/independent")
            .into(),
    ]);
    let charts = Horizontal::new([
        TimeSeriesView::new("West mean plume error (m), when estimated")
            .with_origin("/evidence/error")
            .into(),
        TimeSeriesView::new("West estimates within 1.5 km (of 3)")
            .with_origin("/evidence/close")
            .with_defaults(
                &ScalarAxis::new()
                    .with_range(Range1D::new(0.0, 3.0))
                    .with_zoom_lock(true),
            )
            .into(),
    ]);
    Blueprint::new(Vertical::new([maps.into(), charts.into()]).with_row_shares([2.0, 1.0]))
        .with_blueprint_panel(BlueprintPanel::from_state(PanelState::Hidden))
        .with_selection_panel(SelectionPanel::from_state(PanelState::Hidden))
        .with_time_panel(
            TimePanel::new()
                .with_state(PanelState::Collapsed)
                .with_timeline(TIMELINE)
                .with_playback_speed(60.0),
        )
}

/// North-up image coordinates.
const fn xy(point: Vec2) -> [f32; 2] {
    [point.x, -point.y]
}

/// Static map frame keeps both panels on the same spatial scale.
///
/// # Errors
/// Returns any logging error.
fn frame(rec: &rerun::RecordingStream, path: &str) -> Result<(), Box<dyn Error>> {
    rec.log_static(
        format!("{path}/frame"),
        &rerun::LineStrips2D::new([[
            [2_500.0_f32, -4_350.0_f32],
            [7_500.0, -4_350.0],
            [7_500.0, -5_650.0],
            [2_500.0, -5_650.0],
            [2_500.0, -4_350.0],
        ]])
        .with_colors([rerun::Color::from_rgb(70, 95, 112)]),
    )?;
    rec.log_static(
        format!("{path}/groups"),
        &rerun::Points2D::new([[3_000.0_f32, -5_550.0_f32], [7_000.0, -5_550.0]])
            .with_labels(["West", "East"])
            .with_show_labels(true)
            .with_colors([rerun::Color::from_rgb(152, 174, 189)])
            .with_radii([0.0]),
    )?;
    Ok(())
}

/// Draw truth, actual glider positions, west estimates, and successful cross-group contacts.
///
/// # Errors
/// Returns any logging error.
fn map(
    rec: &rerun::RecordingStream,
    path: &str,
    tick: &Tick,
    contacts: &[Transmission],
) -> Result<(), Box<dyn Error>> {
    rec.log(
        format!("{path}/gliders"),
        &rerun::Points2D::new(tick.vehicles.iter().map(|p| xy(p.position)))
            .with_colors([rerun::Color::from_rgb(110, 209, 247)])
            .with_radii([42.0]),
    )?;
    rec.log(
        format!("{path}/west_estimates"),
        &rerun::Points2D::new(
            tick.vehicles
                .iter()
                .take(3)
                .filter_map(|p| p.estimate)
                .map(xy),
        )
        .with_colors([rerun::Color::from_rgb(255, 172, 99)])
        .with_radii([85.0]),
    )?;
    rec.log(
        format!("{path}/plume"),
        &rerun::Points2D::new([xy(tick.plume_center)])
            .with_colors([rerun::Color::from_rgb(145, 246, 174)])
            .with_labels(["True plume"])
            .with_show_labels(true)
            .with_radii([100.0]),
    )?;
    let lines = contacts
        .iter()
        .filter(|t| t.outcome == Outcome::Delivered && group(t.from) != group(t.to))
        .filter_map(|t| {
            let from = tick.vehicles.get(usize::from(t.from))?;
            let to = tick.vehicles.get(usize::from(t.to))?;
            Some([xy(from.position), xy(to.position)])
        })
        .collect::<Vec<_>>();
    let route = format!("{path}/successful_cross_group_contacts");
    if lines.is_empty() {
        rec.log(route.as_str(), &rerun::Clear::flat())?;
    } else {
        rec.log(
            route.as_str(),
            &rerun::LineStrips2D::new(lines).with_colors([rerun::Color::from_rgb(145, 246, 174)]),
        )?;
    }
    Ok(())
}

/// West-group error among available estimates, plus the count inside the recovery threshold.
fn west(tick: &Tick) -> (Option<f64>, u8) {
    let (sum, total, close) = tick
        .vehicles
        .iter()
        .take(3)
        .filter_map(|sample| sample.estimate)
        .map(|point| point.distance(tick.plume_center))
        .fold((0.0_f64, 0_u8, 0_u8), |(sum, total, close), error| {
            (
                sum + f64::from(error),
                total.saturating_add(1),
                close.saturating_add(u8::from(error <= RECOVERY_M)),
            )
        });
    ((total > 0).then(|| sum / f64::from(total)), close)
}

/// Give both plots consistent names and colors.
///
/// # Errors
/// Returns any logging error.
fn series(rec: &rerun::RecordingStream, loss: Loss) -> Result<(), Box<dyn Error>> {
    let (label, color) = appearance(loss);
    for field in ["error", "close"] {
        rec.log_static(
            format!("evidence/{field}/{}", loss.name()),
            &rerun::SeriesLines::new()
                .with_names([label])
                .with_colors([color]),
        )?;
    }
    Ok(())
}

/// Write both historic runs into a shared recording; the experiment is unchanged.
///
/// # Errors
/// Returns any recording or logging error.
pub(super) fn record(runs: &[(Loss, Run)], path: &Path) -> Result<(), Box<dyn Error>> {
    let rec = rerun::RecordingStreamBuilder::new("shoal-reconnect-paired")
        .with_blueprint(blueprint())
        .save(path)?;
    for (loss, run) in runs {
        trace(&rec, *loss, run)?;
    }
    rec.flush_blocking()?;
    Ok(())
}

/// Write one loss pattern on the common time axis.
///
/// # Errors
/// Returns any logging error.
fn trace(rec: &rerun::RecordingStream, loss: Loss, run: &Run) -> Result<(), Box<dyn Error>> {
    let path = format!("maps/{}", loss.name());
    let error_path = format!("evidence/error/{}", loss.name());
    let close_path = format!("evidence/close/{}", loss.name());
    frame(rec, &path)?;
    series(rec, loss)?;
    let mut remaining = run.transmissions.as_slice();
    for tick in &run.ticks {
        let count = remaining.partition_point(|t| t.sent_ms <= tick.time_ms);
        let (contacts, rest) = remaining
            .split_at_checked(count)
            .ok_or_else(|| std::io::Error::other("invalid replay contact index"))?;
        remaining = rest;
        rec.set_time(TIMELINE, Duration::from_millis(tick.time_ms));
        map(rec, &path, tick, contacts)?;
        let (error, close) = west(tick);
        if let Some(value) = error {
            rec.log(error_path.as_str(), &rerun::Scalars::single(value))?;
        } else {
            rec.log(error_path.as_str(), &rerun::Clear::flat())?;
        }
        rec.log(
            close_path.as_str(),
            &rerun::Scalars::single(f64::from(close)),
        )?;
    }
    Ok(())
}
