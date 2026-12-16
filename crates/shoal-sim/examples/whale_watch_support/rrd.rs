//! Rerun evidence view of the same event ledger that feeds the browser.
use core::{error::Error, time::Duration};
use std::{collections::BTreeMap, path::Path};

use rerun::{
    RecordingStream, RecordingStreamBuilder, Scalars, SeriesLines,
    blueprint::{
        Blueprint, BlueprintPanel, Horizontal, SelectionPanel, Spatial3DView, TextDocumentView,
        TimePanel, TimeSeriesView, Vertical,
    },
    external::re_sdk_types::{
        blueprint::{archetypes::ScalarAxis, components::PanelState},
        components::Range1D,
    },
};

use super::rrd_scene;
use crate::{ContactCase, DEADLINE_S, END_S, Event, LISTENER, Policy, Recording, Run};

/// Shared clock for all traces.
const CLOCK: &str = "watch_time";

/// Render the three paired cases without requiring the viewer to choose entity paths.
fn layout() -> Blueprint {
    let view = |title, origin: &'static str, maximum| {
        TimeSeriesView::new(title)
            .with_origin(origin)
            .with_defaults(&ScalarAxis::new().with_range(Range1D::new(0.0_f64, maximum)))
            .into()
    };
    let ridge_scene = Horizontal::new([
        Spatial3DView::new("Direct only · ridge schematic")
            .with_origin("/scene/star")
            .into(),
        Spatial3DView::new("Peer relay · ridge schematic")
            .with_origin("/scene/relay")
            .into(),
    ]);
    Blueprint::new(
        Vertical::new([
            TextDocumentView::new("Before the ship arrives")
                .with_origin("/watch/story")
                .into(),
            ridge_scene.into(),
            view(
                "Ridge: complete calls at shore (of 3)",
                "/ridge/calls",
                3.1_f64,
            ),
            Horizontal::new([
                view("Clear direct contact", "/clear/calls", 3.1_f64),
                view("Complete partition", "/partition/calls", 3.1_f64),
            ])
            .into(),
            view(
                "Ridge: shore has listener's order receipt (not whale evidence)",
                "/ridge/receipt",
                1.05_f64,
            ),
        ])
        .with_row_shares([1.05, 3.2, 1.3, 0.9, 0.85]),
    )
    .with_blueprint_panel(BlueprintPanel::from_state(PanelState::Hidden))
    .with_selection_panel(SelectionPanel::from_state(PanelState::Hidden))
    .with_time_panel(
        TimePanel::new()
            .with_timeline(CLOCK)
            .with_playback_speed(100.0),
    )
}

/// Record the source ledger as a count of complete call records and a separate receipt.
///
/// # Errors
/// Returns an error if Rerun cannot log a sample.
fn run_series(rec: &RecordingStream, run: &Run) -> Result<(), Box<dyn Error>> {
    let case = match run.case {
        ContactCase::RidgeWindow => "ridge",
        ContactCase::Clear => "clear",
        ContactCase::Partition => "partition",
    };
    let (key, label, color) = match run.policy {
        Policy::Star => ("star", "Direct only", [255, 195, 131]),
        Policy::Relay => ("relay", "Peer relay", [124, 226, 203]),
    };
    let calls_path = format!("{case}/calls/{key}");
    let receipt_path = format!("{case}/receipt/{key}");
    let shore_path = format!("scene/{key}/shore");
    let mut last_count = None;
    for path in [&calls_path, &receipt_path] {
        rec.log_static(
            path.as_str(),
            &SeriesLines::new().with_names([label]).with_colors([color]),
        )?;
    }
    let mut pending = run.events.iter().peekable();
    let mut calls = BTreeMap::<(u8, u16), u8>::new();
    let mut complete = 0_u32;
    let mut receipt = false;
    for second in (0..=END_S).step_by(10) {
        while let Some(entry) = pending.next_if(|entry| entry.second <= second) {
            match entry.event {
                Event::Fragment {
                    observer,
                    call,
                    half,
                    ..
                } => {
                    let bits = calls.entry((observer, call)).or_default();
                    let next = *bits | (1 << half);
                    complete = complete.saturating_add(u32::from(*bits != 3 && next == 3));
                    *bits = next;
                }
                Event::Confirmed { vehicle: LISTENER } => receipt = true,
                Event::Issued
                | Event::Applied { .. }
                | Event::Confirmed { .. }
                | Event::Sent { .. }
                | Event::Heard { .. }
                | Event::Duplicate { .. }
                | Event::ReviewReady
                | Event::SurfaceUpload => {}
            }
        }
        rec.set_time(CLOCK, Duration::from_secs(u64::from(second)));
        rec.log(calls_path.as_str(), &Scalars::single(f64::from(complete)))?;
        if run.case == ContactCase::RidgeWindow && last_count != Some(complete) {
            rrd_scene::shore(rec, &shore_path, complete)?;
            last_count = Some(complete);
        }
        rec.log(
            receipt_path.as_str(),
            &Scalars::single(f64::from(u8::from(receipt))),
        )?;
    }
    Ok(())
}

/// Write an optional RRD, using exactly the run already serialized to JSON.
///
/// # Errors
/// Returns any Rerun logging or file error.
#[expect(
    clippy::redundant_pub_crate,
    reason = "the private example calls its Rerun writer from the crate root"
)]
pub(crate) fn write(recording: &Recording, path: &Path) -> Result<(), Box<dyn Error>> {
    let rec = RecordingStreamBuilder::new("shoal-whale-watch")
        .with_blueprint(layout())
        .save(path)?;
    rec.set_time(CLOCK, Duration::from_secs(u64::from(DEADLINE_S)));
    rec.log(
        "watch/deadline",
        &rerun::TextLog::new("The ship enters the watch area."),
    )?;
    for run in &recording.runs {
        run_series(&rec, run)?;
        if run.case == ContactCase::RidgeWindow {
            let root = match run.policy {
                Policy::Star => "scene/star",
                Policy::Relay => "scene/relay",
            };
            rrd_scene::log(&rec, run, root, CLOCK)?;
        }
    }
    rrd_scene::story(&rec, recording, CLOCK)?;
    rec.flush_blocking()?;
    Ok(())
}
