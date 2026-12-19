//! Native Rerun geometry for the whale watch. Positions are schematic.
use core::{error::Error, time::Duration};

use rerun::{Arrows3D, Boxes3D, Clear, Points3D, RecordingStream, ViewCoordinates};

use crate::{ContactCase, Event, Run};

const SHORE: [f32; 3] = [-2.15, 0.15, 0.06];
const GLIDERS: [[f32; 3]; 3] = [[-1.0, -0.64, 0.20], [0.3, -0.55, -0.12], [1.95, -0.7, 0.12]];

const CENTERS: [[f32; 3]; 4] = [
    [0.0, -1.45, 0.0],
    [0.55, -1.2, -0.25],
    [1.1, -0.95, -0.25],
    [1.6, -1.2, -0.25],
];
const SIZES: [[f32; 3]; 4] = [
    [5.15, 0.12, 2.7],
    [0.7, 0.4, 1.75],
    [0.55, 0.9, 1.75],
    [0.63, 0.4, 1.75],
];

/// Log the shared terrain and named nodes.
///
/// # Errors
/// Returns any Rerun logging error.
fn geometry(rec: &RecordingStream, root: &str, case: ContactCase) -> Result<(), Box<dyn Error>> {
    rec.log_static(root, &ViewCoordinates::RIGHT_HAND_Y_UP())?;
    let terrain = if case == ContactCase::RidgeWindow {
        Boxes3D::from_centers_and_sizes(CENTERS, SIZES).with_colors([
            [33, 62, 75],
            [47, 91, 104],
            [51, 108, 118],
            [47, 91, 104],
        ])
    } else {
        Boxes3D::from_centers_and_sizes([[0.0, -1.45, 0.0]], [[5.15, 0.12, 2.7]])
            .with_colors([[33, 62, 75]])
    };
    rec.log_static(format!("{root}/terrain"), &terrain)?;
    rec.log_static(
        format!("{root}/nodes"),
        &Points3D::new(GLIDERS)
            .with_radii([0.13])
            .with_colors([[109, 203, 229], [109, 203, 229], [255, 173, 97]])
            .with_labels(["A", "B", "C · listener"])
            .with_show_labels(true),
    )?;
    Ok(())
}

/// Draw both policies with the same layout. Arrows come from recorded receipts,
/// not the contact table or lines of sight through the schematic terrain.
///
/// # Errors
/// Returns an error when a ledger node is missing or Rerun cannot write data.
pub(super) fn log(
    rec: &RecordingStream,
    run: &Run,
    root: &str,
    clock: &'static str,
) -> Result<(), Box<dyn Error>> {
    geometry(rec, root, run.case)?;
    let arrows = format!("{root}/delivered");
    for entry in &run.events {
        let Event::Sent {
            from, to, payload, ..
        } = &entry.event
        else {
            continue;
        };
        rec.set_time(clock, Duration::from_secs(u64::from(entry.second)));
        if to.is_empty() {
            rec.log(arrows.as_str(), &Clear::flat())?;
            continue;
        }
        let node_position = |node: u8| {
            node.checked_sub(1).map_or(Ok(SHORE), |index| {
                GLIDERS
                    .get(usize::from(index))
                    .copied()
                    .ok_or("unknown whale-watch node")
            })
        };
        let pos = node_position(*from)?;
        let [from_x, from_y, from_z] = pos;
        let vectors = to
            .iter()
            .map(|&node| {
                let [to_x, to_y, to_z] = node_position(node)?;
                Ok::<_, &str>([to_x - from_x, to_y - from_y, to_z - from_z])
            })
            .collect::<Result<Vec<_>, _>>()?;
        let color = match *payload {
            "call_fragment" => [113, 233, 187],
            "order" => [255, 195, 131],
            _ => [174, 193, 224],
        };
        rec.log(
            arrows.as_str(),
            &Arrows3D::from_vectors(vectors)
                .with_origins([pos])
                .with_colors([color])
                .with_radii([0.026]),
        )?;
    }
    Ok(())
}

/// Show complete calls at the gateway at the same sample time as the chart.
///
/// # Errors
/// Returns any Rerun logging error.
pub(super) fn shore(
    rec: &RecordingStream,
    entity: &str,
    complete: u32,
) -> Result<(), Box<dyn Error>> {
    let color = if complete >= 3 {
        [124, 226, 203]
    } else {
        [231, 202, 158]
    };
    rec.log(
        entity,
        &Points3D::new([SHORE])
            .with_radii([0.15])
            .with_colors([color])
            .with_labels([format!("Shore · {complete}/3 calls")])
            .with_show_labels(true),
    )?;
    Ok(())
}

/// Place short captions at the recorded ridge milestones, not at camera cuts.
///
/// # Errors
/// Returns an error if Rerun cannot write a caption.
pub(super) fn story(
    rec: &RecordingStream,
    recording: &crate::Recording,
    clock: &'static str,
) -> Result<(), Box<dyn Error>> {
    use crate::{ContactCase, LISTENER, Policy};

    let relay = recording
        .runs
        .iter()
        .find(|run| run.case == ContactCase::RidgeWindow && run.policy == Policy::Relay);
    let time = |pick: fn(&Event) -> bool| {
        relay?
            .events
            .iter()
            .find(|item| pick(&item.event))
            .map(|item| item.second)
    };
    let captions = [
        (
            Some(0),
            "Three gliders are listening for right whales. A ridge cuts off the listener’s direct path to shore.",
        ),
        (
            time(|event| matches!(event, Event::Issued)),
            "Shore asks the gliders to send possible whale calls before routine data.",
        ),
        (
            time(|event| {
                matches!(
                    event,
                    Event::Applied {
                        vehicle: LISTENER,
                        ..
                    }
                )
            }),
            "The order reaches the listener through another glider. The direct-only listener has not heard it.",
        ),
        (
            recording.calls_s.first().copied(),
            "Glider C records a possible call. Shore needs three complete calls before it can review the evidence.",
        ),
        (
            relay.and_then(|run| run.ready_s),
            "The relays get the third call to shore before the ship arrives. The direct-only run is still waiting.",
        ),
        (
            Some(recording.deadline_s),
            "The ship enters the watch area. Shore has three complete calls with relay and none with direct-only reporting.",
        ),
        (
            Some(recording.surface_s),
            "Glider C surfaces. Its calls finally reach shore in the direct-only run, after the deadline.",
        ),
    ];
    for (second, caption) in captions {
        if let Some(second) = second {
            rec.set_time(clock, Duration::from_secs(u64::from(second)));
            rec.log("watch/story", &rerun::TextDocument::new(caption))?;
        }
    }
    Ok(())
}

/// Frame the selected control without reusing ridge captions or inferring paths.
///
/// # Errors
/// Returns any Rerun logging error.
pub(super) fn control_story(
    rec: &RecordingStream,
    recording: &crate::Recording,
    case: ContactCase,
    clock: &'static str,
) -> Result<(), Box<dyn Error>> {
    let (opening, deadline) = match case {
        ContactCase::Clear => (
            "Clear direct contact: the listening glider can reach shore underwater.",
            "The ship enters the watch area. Both fleets got enough evidence in time.",
        ),
        ContactCase::Partition => (
            "Complete partition: nobody can hear the listening glider underwater.",
            "The ship enters the watch area. Neither fleet has enough evidence yet.",
        ),
        ContactCase::RidgeWindow => return Ok(()),
    };
    for (second, caption) in [(0, opening), (recording.deadline_s, deadline)] {
        rec.set_time(clock, Duration::from_secs(u64::from(second)));
        rec.log("watch/story", &rerun::TextDocument::new(caption))?;
    }
    Ok(())
}
