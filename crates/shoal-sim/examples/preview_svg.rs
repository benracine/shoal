//! Writes an animated SVG of early sim time for the README / Pages preview.
//!
//! Compact stand-in for the first-five-minutes GIF: subsampled positions from
//! a two-hour value-per-byte run, SMIL-cycled so the Pages site can show motion
//! before a captured Rerun GIF lands.

use core::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use shoal_protocol::Strategy;
use shoal_sim::{Config, Run, Tick, run};
use shoal_vehicle::Role;

/// Preview canvas width, SVG user units.
const WIDTH: f32 = 720.0;
/// Preview canvas height, SVG user units.
const HEIGHT: f32 = 405.0;
/// Full SMIL loop length, seconds.
const LOOP_S: f32 = 8.0;
/// How many subsampled ticks to draw.
const FRAME_COUNT: usize = 24;

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "example progress and errors"
)]
fn main() -> ExitCode {
    let out = std::env::args().nth(1).map_or_else(
        || PathBuf::from("docs/images/shoal-preview.svg"),
        PathBuf::from,
    );
    let mut config = Config::new(1, Strategy::ValuePerByte, 0.3);
    config.duration_s = 2 * 3_600;
    let executed = run(&config);
    let svg = render(&executed);
    if let Err(err) = fs::write(&out, &svg) {
        eprintln!("write {}: {err}", out.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {} ({} bytes)", out.display(), svg.len());
    ExitCode::SUCCESS
}

/// Subsamples evenly across the run and draws each sample as an SVG group.
fn render(executed: &Run) -> String {
    let domain = executed.config.domain_m;
    let picked = sample_ticks(&executed.ticks, FRAME_COUNT);
    let count = u16::try_from(picked.len().max(1)).unwrap_or(1);
    let slot_s = LOOP_S / f32::from(count);

    let mut body = String::new();
    for (index, tick) in picked.iter().enumerate() {
        append_frame(&mut body, tick, domain, index, slot_s);
    }

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {HEIGHT}\" role=\"img\"\n\
  aria-label=\"Animated preview: twelve gliders and a drifting plume over early sim time\">\n\
  <defs>\n\
    <radialGradient id=\"bg\" cx=\"50%\" cy=\"45%\" r=\"70%\">\n\
      <stop offset=\"0%\" stop-color=\"#0d3d42\"/>\n\
      <stop offset=\"55%\" stop-color=\"#082830\"/>\n\
      <stop offset=\"100%\" stop-color=\"#040a10\"/>\n\
    </radialGradient>\n\
  </defs>\n\
  <rect width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"url(#bg)\"/>\n\
  <text x=\"16\" y=\"28\" fill=\"#8b96a8\" font-family=\"ui-sans-serif, system-ui, sans-serif\" font-size=\"13\">\n\
    Early run · value per byte · seed 1\n\
  </text>\n\
{body}</svg>\n"
    )
}

/// Picks up to `want` ticks spaced evenly through `ticks`.
fn sample_ticks(ticks: &[Tick], want: usize) -> Vec<&Tick> {
    let total = ticks.len().max(1);
    let want = want.max(1);
    let stride = total.checked_div(want).unwrap_or(1).max(1);
    ticks.iter().step_by(stride).take(want).collect()
}

/// One SMIL-cycled frame: plume ellipse plus vehicle dots.
fn append_frame(body: &mut String, tick: &Tick, domain: f32, index: usize, slot_s: f32) {
    let begin = f32::from(u16::try_from(index).unwrap_or(0)) * slot_s;
    let hold = slot_s / LOOP_S;
    push_line(
        body,
        &format!(
            "  <g opacity=\"0\">\n    <animate attributeName=\"opacity\" values=\"1;1;0;0\" keyTimes=\"0;{hold:.4};{hold:.4};1\" dur=\"{LOOP_S}s\" begin=\"{begin:.3}s\" repeatCount=\"indefinite\"/>"
        ),
    );
    let px = map_x(tick.plume_center.x, domain);
    let py = map_y(tick.plume_center.y, domain);
    let rx = (tick.plume_sigma / domain * WIDTH * 0.55).clamp(28.0, 120.0);
    let ry = (tick.plume_sigma / domain * HEIGHT * 0.45).clamp(20.0, 90.0);
    push_line(
        body,
        &format!(
            "    <ellipse cx=\"{px:.1}\" cy=\"{py:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"#e8b84a\" opacity=\"0.85\"/>"
        ),
    );
    for (id, vehicle) in tick.vehicles.iter().enumerate() {
        let color = match vehicle.role {
            Role::Tracker => "#67e8f9",
            Role::Surveyor => "#f4f7fb",
        };
        let radius = if matches!(vehicle.role, Role::Tracker) {
            4.5_f32
        } else {
            3.2_f32
        };
        let cx = map_x(vehicle.position.x, domain);
        let cy = map_y(vehicle.position.y, domain);
        push_line(
            body,
            &format!(
                "    <circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{radius}\" fill=\"{color}\" opacity=\"0.95\"><title>v{id}</title></circle>"
            ),
        );
    }
    push_line(body, "  </g>");
}

/// Appends `line` and a newline; `String` writes never fail.
fn push_line(body: &mut String, line: &str) {
    writeln!(body, "{line}").unwrap_or_default();
}

/// East meters → SVG x.
fn map_x(meters: f32, domain: f32) -> f32 {
    (meters / domain * WIDTH).clamp(0.0, WIDTH)
}

/// North meters → SVG y.
fn map_y(meters: f32, domain: f32) -> f32 {
    (meters / domain * HEIGHT).clamp(0.0, HEIGHT)
}
