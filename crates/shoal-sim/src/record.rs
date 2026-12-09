//! Turns an event log into a Rerun recording.
//!
//! The ocean view shows the plume, the fleet (trackers vs surveyors), each
//! vehicle's plume estimate with a rubber-band to the truth, peer positions
//! faded by age, a bright ring on the vehicle that is transmitting, and one
//! arrow per reception. Delivered frames are blue, losses are red, and frames
//! rejected by their checksum are amber. A text log marks plume replacements,
//! first detections, and tracker turns toward an estimate. Charts carry fleet
//! medians for picture error and status age, frames delivered vs lost, and how
//! many vehicles are tracking.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use shoal_environment::{Environment, Vec2};
use shoal_protocol::MEMORY_S;
use shoal_vehicle::{DETECTION_THRESHOLD, Mode, Role};

use crate::run::{Outcome, Run, Tick, Transmission, VehicleSample};

/// Plume image side length, pixels. The image spans the whole domain.
const GRID: u16 = 200;
/// Current arrows per domain side.
const ARROWS: u16 = 20;
/// Log the plume image every this many ticks.
const PLUME_EVERY: usize = 10;
/// Log chart scalars every this many ticks (~2 minutes of sim time).
const METRICS_EVERY: usize = 6;
/// Trail length per vehicle, samples.
const TRAIL_LEN: usize = 60;
/// Plays a 12-hour run in about six minutes so story beats stay readable.
const PLAYBACK_SPEED: f64 = 120.0;
/// Jump this far and the source was replaced, meters.
const HANDOFF_JUMP_M: f32 = 2_000.0;

/// Why a recording could not be written.
#[derive(Debug)]
pub enum RecordError {
    /// The recording stream rejected a call, or the file could not be written.
    Log(String),
}

impl core::fmt::Display for RecordError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Log(detail) => write!(f, "could not write the recording: {detail}"),
        }
    }
}

impl core::error::Error for RecordError {}

/// Keeps the cause of a failed log call.
///
/// # Errors
///
/// [`RecordError::Log`] carrying the text of `result`'s error.
fn logged<T, E: core::fmt::Display>(result: Result<T, E>) -> Result<T, RecordError> {
    result.map_err(|err| RecordError::Log(err.to_string()))
}

/// Writes `run` to `path` with a blueprint that already lays the story out.
///
/// # Errors
///
/// [`RecordError::Log`] if the file cannot be written or a log call is rejected.
pub fn record(run: &Run, path: impl AsRef<Path>) -> Result<(), RecordError> {
    let rec = rerun::RecordingStreamBuilder::new("shoal")
        .with_blueprint(blueprint())
        .save(path.as_ref())
        .map_err(|err| RecordError::Log(err.to_string()))?;
    let cell = run.config.domain_m / f32::from(GRID);
    log_currents(&rec, run.config.domain_m, cell)?;
    log_metric_styles(&rec)?;

    let mut trails: Vec<VecDeque<Vec2>> =
        vec![
            VecDeque::with_capacity(TRAIL_LEN);
            run.ticks.first().map_or(0, |tick| tick.vehicles.len())
        ];
    let mut prev_ms = 0_u64;
    for (i, tick) in run.ticks.iter().enumerate() {
        rec.set_time("sim_time", sim_time(tick.time_ms));
        if i.is_multiple_of(PLUME_EVERY) {
            logged(rec.log("ocean/plume", &plume_image(tick, cell, run.config.domain_m)))?;
        }
        log_fleet(&rec, tick, &mut trails, cell)?;
        if i.is_multiple_of(METRICS_EVERY) {
            log_metrics(&rec, tick, &run.transmissions, prev_ms)?;
            prev_ms = tick.time_ms;
        }
    }
    log_transmitters(&rec, run, cell)?;
    log_links(&rec, run, cell)?;
    log_story_beats(&rec, run)?;
    Ok(())
}

/// Ocean and story log on the left, the four charts on the right.
fn blueprint() -> rerun::blueprint::Blueprint {
    use rerun::blueprint::{
        Blueprint, Horizontal, Spatial2DView, TextLogView, TimePanel, TimeSeriesView, Vertical,
    };
    use rerun::external::re_sdk_types::blueprint::archetypes::ScalarAxis;
    use rerun::external::re_sdk_types::components::Range1D;

    let ocean = Spatial2DView::new("Ocean").with_origin("/ocean");
    let story = TextLogView::new("Story").with_origin("/story");
    let left = Vertical::new([ocean.into(), story.into()]).with_row_shares([5.0, 1.2]);
    // Locked Y ranges so late-run zoom does not leave the series floating in
    // empty space or collapse a flat zero onto ±1.
    let picture = TimeSeriesView::new("Picture error (m)")
        .with_origin("/metrics/picture_error")
        .with_defaults(
            &ScalarAxis::new()
                .with_range(Range1D::new(0.0, 3_500.0))
                .with_zoom_lock(true),
        );
    let status = TimeSeriesView::new("Status age (s)")
        .with_origin("/metrics/status_age")
        .with_defaults(
            &ScalarAxis::new()
                .with_range(Range1D::new(0.0, 8_000.0))
                .with_zoom_lock(true),
        );
    let frames = TimeSeriesView::new("Frames this window")
        .with_origin("/metrics/channel")
        .with_defaults(
            &ScalarAxis::new()
                .with_range(Range1D::new(0.0, 100.0))
                .with_zoom_lock(true),
        );
    let tracking = TimeSeriesView::new("Vehicles tracking")
        .with_origin("/metrics/tracking")
        .with_defaults(
            &ScalarAxis::new()
                .with_range(Range1D::new(0.0, 4.0))
                .with_zoom_lock(true),
        );
    let charts = Vertical::new([
        picture.into(),
        status.into(),
        frames.into(),
        tracking.into(),
    ]);
    Blueprint::new(Horizontal::new([left.into(), charts.into()]).with_column_shares([3.0, 2.0]))
        .with_time_panel(
            TimePanel::new()
                .with_timeline("sim_time")
                .with_playback_speed(PLAYBACK_SPEED),
        )
}

/// Logs the steady current field once.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the static log call.
fn log_currents(rec: &rerun::RecordingStream, domain_m: f32, cell: f32) -> Result<(), RecordError> {
    let env = Environment::new(domain_m);
    let step = domain_m / f32::from(ARROWS);
    let mut origins = Vec::new();
    let mut vectors = Vec::new();
    for i in 0..ARROWS {
        for j in 0..ARROWS {
            let p = Vec2::new((f32::from(i) + 0.5) * step, (f32::from(j) + 0.5) * step);
            origins.push(view_xy(to_view(p, cell)));
            let v = env.current(p).scale(1_500.0 / cell);
            vectors.push([v.x, v.y]);
        }
    }
    rec.log_static(
        "ocean/currents",
        &rerun::Arrows2D::from_vectors(vectors)
            .with_origins(origins)
            .with_colors([rerun::Color::from_rgb(120, 160, 200)]),
    )
    .map_err(|err| RecordError::Log(err.to_string()))
}

/// One in-range reception drawn on the ocean: what happened, and the two ends.
type Arrow = (Outcome, Vec2, Vec2);

/// Logs vehicles, trails, estimates, error bands, and faded peer beliefs.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_fleet(
    rec: &rerun::RecordingStream,
    tick: &Tick,
    trails: &mut [VecDeque<Vec2>],
    cell: f32,
) -> Result<(), RecordError> {
    log_plume_center(rec, tick, cell)?;
    log_bodies(rec, tick, trails, cell)?;
    log_estimates(rec, tick, cell)?;
    log_error_bands(rec, tick, cell)?;
    log_beliefs(rec, tick, cell)
}

/// Logs the true plume center.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the log call.
fn log_plume_center(
    rec: &rerun::RecordingStream,
    tick: &Tick,
    cell: f32,
) -> Result<(), RecordError> {
    logged(
        rec.log(
            "ocean/plume_center",
            &rerun::Points2D::new([view_xy(to_view(tick.plume_center, cell))])
                .with_radii([2.5])
                .with_colors([rerun::Color::from_rgb(255, 60, 60)]),
        ),
    )
}

/// Logs vehicle positions, role-aware labels, and trails.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_bodies(
    rec: &rerun::RecordingStream,
    tick: &Tick,
    trails: &mut [VecDeque<Vec2>],
    cell: f32,
) -> Result<(), RecordError> {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut radii = Vec::new();
    let mut labels = Vec::new();
    let mut strips = Vec::new();
    let mut strip_colors = Vec::new();
    for (i, v) in tick.vehicles.iter().enumerate() {
        let p = to_view(v.position, cell);
        if let Some(trail) = trails.get_mut(i) {
            if trail.len() == TRAIL_LEN {
                let _: Option<Vec2> = trail.pop_front();
            }
            trail.push_back(p);
            strips.push(trail.iter().copied().map(view_xy).collect::<Vec<_>>());
            strip_colors.push(role_trail_color(v.role, v.mode));
        }
        positions.push(view_xy(p));
        colors.push(role_body_color(v.role, v.mode));
        radii.push(role_radius(v.role));
        labels.push(role_label(i, v.role));
    }
    logged(
        rec.log(
            "ocean/trails",
            &rerun::LineStrips2D::new(strips)
                .with_radii([0.35])
                .with_colors(strip_colors),
        ),
    )?;
    logged(
        rec.log(
            "ocean/vehicles",
            &rerun::Points2D::new(positions)
                .with_radii(radii)
                .with_colors(colors)
                .with_labels(labels),
        ),
    )
}

/// Logs each vehicle's estimate of the plume center.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the log call.
fn log_estimates(rec: &rerun::RecordingStream, tick: &Tick, cell: f32) -> Result<(), RecordError> {
    let estimates: Vec<[f32; 2]> = tick
        .vehicles
        .iter()
        .filter_map(|v| v.estimate.map(|p| to_view(p, cell)))
        .map(view_xy)
        .collect();
    logged(
        rec.log(
            "ocean/estimates",
            &rerun::Points2D::new(estimates)
                .with_radii([2.0])
                .with_colors([rerun::Color::from_rgb(255, 210, 60)]),
        ),
    )
}

/// Logs a rubber band from each estimate to the true plume center.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the log call.
fn log_error_bands(rec: &rerun::RecordingStream, tick: &Tick, cell: f32) -> Result<(), RecordError> {
    let truth = view_xy(to_view(tick.plume_center, cell));
    let strips: Vec<Vec<[f32; 2]>> = tick
        .vehicles
        .iter()
        .filter_map(|v| {
            let estimate = v.estimate?;
            Some(vec![view_xy(to_view(estimate, cell)), truth])
        })
        .collect();
    logged(
        rec.log(
            "ocean/error_bands",
            &rerun::LineStrips2D::new(strips)
                .with_radii([0.45])
                .with_colors([rerun::Color::from_unmultiplied_rgba(255, 210, 60, 160)]),
        ),
    )
}

/// Logs where each vehicle thinks its peers are, faded by status age.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the log call.
fn log_beliefs(rec: &rerun::RecordingStream, tick: &Tick, cell: f32) -> Result<(), RecordError> {
    let mut belief_at = Vec::new();
    let mut belief_color = Vec::new();
    for v in &tick.vehicles {
        push_beliefs(v, cell, &mut belief_at, &mut belief_color);
    }
    logged(
        rec.log(
            "ocean/beliefs",
            &rerun::Points2D::new(belief_at)
                .with_radii([1.0])
                .with_colors(belief_color),
        ),
    )
}

/// Appends one vehicle's peer beliefs.
fn push_beliefs(
    vehicle: &VehicleSample,
    cell: f32,
    at: &mut Vec<[f32; 2]>,
    color: &mut Vec<rerun::Color>,
) {
    for belief in &vehicle.beliefs {
        let Some(p) = belief.position else { continue };
        at.push(view_xy(to_view(p, cell)));
        color.push(rerun::Color::from_unmultiplied_rgba(
            230,
            230,
            235,
            fade(belief.age_s),
        ));
    }
}

/// Path, RGB, legend name, and stroke width for one chart series.
struct MetricStyle {
    path: &'static str,
    rgb: [u8; 3],
    name: &'static str,
    width: f32,
}

/// Distinct colors per series. Y-axis ranges live on the blueprint `ScalarAxis`.
const METRIC_STYLES: &[MetricStyle] = &[
    MetricStyle {
        path: "metrics/picture_error/median",
        rgb: [80, 200, 255],
        name: "median",
        width: 2.0,
    },
    MetricStyle {
        path: "metrics/picture_error/p95",
        rgb: [255, 140, 60],
        name: "p95",
        width: 2.0,
    },
    MetricStyle {
        path: "metrics/status_age/median",
        rgb: [180, 140, 255],
        name: "status age",
        width: 2.0,
    },
    MetricStyle {
        path: "metrics/channel/delivered",
        rgb: [80, 220, 140],
        name: "delivered",
        width: 2.0,
    },
    MetricStyle {
        path: "metrics/channel/lost",
        rgb: [255, 90, 110],
        name: "lost",
        width: 2.0,
    },
    MetricStyle {
        path: "metrics/tracking/count",
        rgb: [255, 210, 60],
        name: "tracking",
        width: 2.0,
    },
];

/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a static log call.
fn log_metric_styles(rec: &rerun::RecordingStream) -> Result<(), RecordError> {
    for style in METRIC_STYLES {
        logged(
            rec.log_static(
                style.path,
                &rerun::SeriesLines::new()
                    .with_colors([rerun::Color::from_rgb(
                        style.rgb[0],
                        style.rgb[1],
                        style.rgb[2],
                    )])
                    .with_names([style.name])
                    .with_widths([style.width]),
            ),
        )?;
    }
    Ok(())
}

/// Logs calm fleet-level chart series for the window ending at `tick`.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_metrics(
    rec: &rerun::RecordingStream,
    tick: &Tick,
    transmissions: &[Transmission],
    since_ms: u64,
) -> Result<(), RecordError> {
    let mut errors: Vec<f32> = tick.vehicles.iter().map(|v| v.error_m).collect();
    let mut ages: Vec<f32> = tick
        .vehicles
        .iter()
        .map(VehicleSample::mean_status_age_s)
        .collect();
    let tracking = tick
        .vehicles
        .iter()
        .filter(|v| v.mode == Mode::Tracking)
        .count();
    let (delivered, lost) = frame_counts(transmissions, since_ms, tick.time_ms);

    logged(rec.log(
        "metrics/picture_error/median",
        &rerun::Scalars::single(f64::from(median(&mut errors))),
    ))?;
    logged(rec.log(
        "metrics/picture_error/p95",
        &rerun::Scalars::single(f64::from(percentile(&mut errors, 0.95))),
    ))?;
    logged(rec.log(
        "metrics/status_age/median",
        &rerun::Scalars::single(f64::from(median(&mut ages))),
    ))?;
    logged(rec.log(
        "metrics/channel/delivered",
        &rerun::Scalars::single(f64::from(delivered)),
    ))?;
    logged(rec.log(
        "metrics/channel/lost",
        &rerun::Scalars::single(f64::from(lost)),
    ))?;
    logged(rec.log(
        "metrics/tracking/count",
        &rerun::Scalars::single(f64::from(u32::try_from(tracking).unwrap_or(u32::MAX))),
    ))?;
    Ok(())
}

/// In-range receptions in `(since_ms, until_ms]`: delivered vs dropped/corrupt.
/// Out-of-range attempts are skipped so the chart tracks the channel, not geometry.
fn frame_counts(transmissions: &[Transmission], since_ms: u64, until_ms: u64) -> (u32, u32) {
    let mut delivered = 0_u32;
    let mut lost = 0_u32;
    for t in transmissions {
        if t.sent_ms <= since_ms || t.sent_ms > until_ms {
            continue;
        }
        match t.outcome {
            Outcome::Delivered => delivered = delivered.saturating_add(1),
            Outcome::Lost | Outcome::Corrupt => lost = lost.saturating_add(1),
            Outcome::OutOfRange => {}
        }
    }
    (delivered, lost)
}

/// Median of `values`, or 0 when empty. Reorders `values`.
fn median(values: &mut [f32]) -> f32 {
    percentile(values, 0.5)
}

/// Nearest-rank percentile of `values`, or 0 when empty. Reorders `values`.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the rank is clamped to the slice, which is far below 2^24 long"
)]
fn percentile(values: &mut [f32], p: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_unstable_by(f32::total_cmp);
    let last = values.len().saturating_sub(1);
    let rank = (p.clamp(0.0, 1.0) * last as f32).round() as usize;
    values.get(rank.min(last)).copied().unwrap_or_default()
}

/// Bright ring on each vehicle that is transmitting at that slot.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_transmitters(rec: &rerun::RecordingStream, run: &Run, cell: f32) -> Result<(), RecordError> {
    let mut by_slot: BTreeMap<u64, BTreeSet<u8>> = BTreeMap::new();
    for t in &run.transmissions {
        let _inserted = by_slot.entry(t.sent_ms).or_default().insert(t.from);
    }
    for (sent_ms, senders) in by_slot {
        let Some(tick) = sample_at(&run.ticks, sent_ms) else {
            continue;
        };
        let mut positions = Vec::new();
        let mut labels = Vec::new();
        for id in senders {
            let Some(vehicle) = tick.vehicles.get(usize::from(id)) else {
                continue;
            };
            positions.push(view_xy(to_view(vehicle.position, cell)));
            labels.push(role_label(usize::from(id), vehicle.role));
        }
        if positions.is_empty() {
            continue;
        }
        rec.set_time("sim_time", sim_time(sent_ms));
        logged(
            rec.log(
                "ocean/tx",
                &rerun::Points2D::new(positions)
                    .with_radii([4.0])
                    .with_colors([rerun::Color::from_unmultiplied_rgba(255, 255, 255, 90)])
                    .with_labels(labels),
            ),
        )?;
    }
    Ok(())
}

/// One arrow per in-range reception, at the moment it arrives.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_links(rec: &rerun::RecordingStream, run: &Run, cell: f32) -> Result<(), RecordError> {
    let mut groups: BTreeMap<u64, Vec<Arrow>> = BTreeMap::new();
    for t in &run.transmissions {
        if t.outcome == Outcome::OutOfRange {
            continue;
        }
        let Some(tick) = sample_at(&run.ticks, t.sent_ms) else {
            continue;
        };
        let Some(from) = tick.vehicles.get(usize::from(t.from)) else {
            continue;
        };
        let Some(to) = tick.vehicles.get(usize::from(t.to)) else {
            continue;
        };
        let origin = to_view(from.position, cell);
        let dest = to_view(to.position, cell);
        groups
            .entry(t.arrival_ms)
            .or_default()
            .push((t.outcome, origin, dest));
    }
    for (time, links) in groups {
        rec.set_time("sim_time", sim_time(time));
        let origins: Vec<[f32; 2]> = links.iter().map(|(_, a, _)| view_xy(*a)).collect();
        let vectors: Vec<[f32; 2]> = links
            .iter()
            .map(|(_, a, b)| view_xy(Vec2::new(b.x - a.x, b.y - a.y)))
            .collect();
        let colors: Vec<rerun::Color> = links.iter().map(|(o, _, _)| link_color(*o)).collect();
        logged(
            rec.log(
                "ocean/links",
                &rerun::Arrows2D::from_vectors(vectors)
                    .with_origins(origins)
                    .with_colors(colors)
                    .with_radii([0.85]),
            ),
        )?;
    }
    Ok(())
}

/// Timeline captions for plume handoffs, first detections, and tracker turns.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects a log call.
fn log_story_beats(rec: &rerun::RecordingStream, run: &Run) -> Result<(), RecordError> {
    let mut prev_center: Option<Vec2> = None;
    let mut detected: BTreeSet<usize> = BTreeSet::new();
    let mut prev_mode: BTreeMap<usize, Mode> = BTreeMap::new();

    for tick in &run.ticks {
        rec.set_time("sim_time", sim_time(tick.time_ms));
        if let Some(prev) = prev_center {
            if prev.distance(tick.plume_center) >= HANDOFF_JUMP_M {
                story(
                    rec,
                    "Plume replaced — new source far from the corpse",
                    rerun::Color::from_rgb(255, 90, 90),
                )?;
            }
        }
        prev_center = Some(tick.plume_center);

        for (i, vehicle) in tick.vehicles.iter().enumerate() {
            if vehicle.reading >= DETECTION_THRESHOLD && detected.insert(i) {
                story(
                    rec,
                    &format!("{} detects the plume", role_label(i, vehicle.role)),
                    rerun::Color::from_rgb(80, 255, 140),
                )?;
            }
            if vehicle.role == Role::Tracker {
                let turned = matches!(
                    (prev_mode.get(&i).copied(), vehicle.mode),
                    (Some(Mode::Searching | Mode::Tracking), Mode::Converging)
                );
                if turned {
                    story(
                        rec,
                        &format!(
                            "{} steers toward its plume estimate",
                            role_label(i, vehicle.role)
                        ),
                        rerun::Color::from_rgb(120, 180, 255),
                    )?;
                }
            }
            let _prior = prev_mode.insert(i, vehicle.mode);
        }
    }
    Ok(())
}

/// Logs one story-line caption.
///
/// # Errors
///
/// [`RecordError::Log`] if the recording rejects the log call.
fn story(
    rec: &rerun::RecordingStream,
    text: &str,
    color: rerun::Color,
) -> Result<(), RecordError> {
    logged(
        rec.log(
            "story/beats",
            &rerun::TextLog::new(text)
                .with_level(rerun::TextLogLevel::INFO)
                .with_color(color),
        ),
    )
}

/// The latest sample at or before `time_ms`.
fn sample_at(ticks: &[Tick], time_ms: u64) -> Option<&Tick> {
    let i = ticks.partition_point(|t| t.time_ms <= time_ms);
    i.checked_sub(1).and_then(|i| ticks.get(i))
}

/// Sim milliseconds to a timeline duration.
fn sim_time(ms: u64) -> core::time::Duration {
    let secs = ms.div_euclid(1_000);
    let sub = u32::try_from(ms.rem_euclid(1_000).saturating_mul(1_000_000)).unwrap_or(0);
    core::time::Duration::new(secs, sub)
}

/// World meters to plume-image pixel coordinates.
fn to_view(p: Vec2, cell: f32) -> Vec2 {
    Vec2::new(p.x / cell, p.y / cell)
}

/// A view-space point as the pair Rerun wants.
const fn view_xy(p: Vec2) -> [f32; 2] {
    [p.x, p.y]
}

/// Opacity of a belief from its age. Fresh is opaque; an hour is a ghost.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to [1, 255] before the cast"
)]
fn fade(age_s: u32) -> u8 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "status ages stay far below 2^24 seconds, where f32 is exact"
    )]
    let age = age_s as f32;
    let x = libm::expf(-age / MEMORY_S);
    (x.clamp(1.0 / 255.0, 1.0) * 255.0).round() as u8
}

/// Delivered frames are blue, losses red, checksum failures amber.
fn link_color(outcome: Outcome) -> rerun::Color {
    match outcome {
        Outcome::Delivered => rerun::Color::from_rgb(80, 160, 255),
        Outcome::Lost => rerun::Color::from_rgb(255, 60, 60),
        Outcome::Corrupt => rerun::Color::from_rgb(255, 170, 40),
        Outcome::OutOfRange => rerun::Color::from_rgb(80, 80, 90),
    }
}

/// Tracker dots stay larger than surveyors so the mission mix reads at a glance.
fn role_radius(role: Role) -> f32 {
    match role {
        Role::Tracker => 2.4,
        Role::Surveyor => 1.3,
    }
}

/// Short role-aware label: `T0`, `S3`, …
fn role_label(index: usize, role: Role) -> String {
    match role {
        Role::Tracker => format!("T{index}"),
        Role::Surveyor => format!("S{index}"),
    }
}

/// Body color: trackers keep mode hues; surveyors stay cooler so roles separate.
fn role_body_color(role: Role, mode: Mode) -> rerun::Color {
    match role {
        Role::Tracker => match mode {
            Mode::Tracking => rerun::Color::from_rgb(80, 255, 120),
            Mode::Searching => rerun::Color::from_rgb(103, 232, 249),
            Mode::Converging => rerun::Color::from_rgb(120, 180, 255),
            Mode::Surveying => rerun::Color::from_rgb(160, 160, 170),
        },
        Role::Surveyor => match mode {
            Mode::Surveying => rerun::Color::from_rgb(200, 210, 220),
            Mode::Tracking => rerun::Color::from_rgb(140, 220, 170),
            Mode::Searching => rerun::Color::from_rgb(190, 200, 210),
            Mode::Converging => rerun::Color::from_rgb(150, 175, 210),
        },
    }
}

/// Trail color matches the body, slightly dimmer.
fn role_trail_color(role: Role, mode: Mode) -> rerun::Color {
    let body = role_body_color(role, mode);
    let [r, g, b, _] = body.to_array();
    rerun::Color::from_unmultiplied_rgba(r, g, b, 180)
}

/// Rasterizes the plume at this tick onto a `GRID` by `GRID` image.
fn plume_image(tick: &Tick, cell: f32, domain_m: f32) -> rerun::Image {
    let mut env = Environment::new(domain_m);
    env.plume_center = tick.plume_center;
    env.plume_sigma = tick.plume_sigma;
    let side = usize::from(GRID);
    let mut rgb = Vec::with_capacity(side.saturating_mul(side).saturating_mul(3));
    for row in 0..GRID {
        for col in 0..GRID {
            let p = Vec2::new((f32::from(col) + 0.5) * cell, (f32::from(row) + 0.5) * cell);
            rgb.extend(shade(env.concentration(p)));
        }
    }
    rerun::Image::from_rgb24(rgb, [u32::from(GRID); 2])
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

#[cfg(test)]
#[expect(
    clippy::missing_panics_doc,
    reason = "tests panic on failure by design"
)]
mod tests {
    use super::{GRID, fade, record, shade};
    use crate::run::{Config, run};
    use shoal_protocol::Strategy;

    #[test]
    fn shade_endpoints() {
        assert_eq!(shade(0.0), [20, 40, 90], "background color");
        assert_eq!(shade(1.0), [255, 220, 30], "peak color");
    }

    #[test]
    fn image_spans_the_reference_domain() {
        let cell = 10_000.0 / f32::from(GRID);
        assert!(
            f32::from(GRID).mul_add(cell, -10_000.0).abs() <= f32::EPSILON,
            "GRID cells cover 10 km"
        );
    }

    #[test]
    fn fresh_beliefs_are_opaque_and_old_ones_fade() {
        assert_eq!(fade(0), 255, "just heard");
        assert!(fade(3_600) < 40, "an hour-old position is a ghost");
    }

    #[test]
    fn recording_a_short_run_writes_a_file() {
        let dir = std::env::var_os("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, std::path::PathBuf::from);
        let path = dir.join(format!("shoal-record-{}.rrd", std::process::id()));
        let run = run(&Config {
            duration_s: 60,
            vehicles: 4,
            trackers: 1,
            ..Config::new(1, Strategy::ValuePerByte, 0.3)
        });
        record(&run, &path).expect("records");
        let len = std::fs::metadata(&path).expect("written").len();
        drop(std::fs::remove_file(&path));
        assert!(len > 0, "recording is not empty");
    }
}
