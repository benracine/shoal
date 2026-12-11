//! Controlled variations of the default experiment, separate from the hosted replay.

use core::error::Error;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use super::{
    Control, Depth, FLEET, Loss, Metrics, Policy, RETURN_S, Setup, Trial, matched_loss, simulate,
};

/// Change one condition at a time; all other settings stay at baseline.
fn variants() -> impl Iterator<Item = (&'static str, Setup)> {
    let baseline = Setup::default();
    let phases = (0..FLEET).map(move |first_sender| {
        (
            "slot_owner",
            Setup {
                first_sender,
                ..baseline
            },
        )
    });
    let move_times = [120, 600, 1_800, 2_340, 2_520]
        .into_iter()
        .map(move |move_s| ("move_time", Setup { move_s, ..baseline }));
    let extra = [
        ("local_only", Control::LocalOnly),
        ("swap_groups", Control::SwapGroups),
        ("soft_range", Control::SoftRange),
        ("minute_bursts", Control::MinuteBursts),
        ("offset_slots", Control::OffsetSlots),
        ("coarse_grid", Control::CoarseGrid),
        ("short_window", Control::ShortWindow),
        ("long_window", Control::LongWindow),
        ("fast_decay", Control::FastDecay),
        ("slow_decay", Control::SlowDecay),
    ]
    .into_iter()
    .map(move |(label, control)| {
        (
            label,
            Setup {
                control,
                ..baseline
            },
        )
    });
    phases.chain(move_times).chain(extra)
}

/// Export independent sensitivity cases without rewriting the default recording.
/// # Errors
/// Returns simulation and file I/O errors.
pub(super) fn write(out: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(out)?;
    let mut file = BufWriter::new(File::create(out.join("comparison.csv"))?);
    writeln!(
        file,
        "case,first_sender,move_s,score_from_s,seed,loss,depth,policy,matched_loss,eligible_cross,delivered_cross,bytes_sent,west_missing_fraction,recovery_s"
    )?;
    for (case, setup) in variants() {
        for trial in paired_trials(setup) {
            let run =
                simulate(trial).map_err(|e| std::io::Error::other(format!("frame: {e:?}")))?;
            let score_from_s = RETURN_S.max(setup.move_s);
            write!(
                file,
                "{case},{},{},{score_from_s},",
                setup.first_sender, setup.move_s
            )?;
            Metrics::at_time(&run, score_from_s).write(trial, &mut file)?;
        }
    }
    file.flush()?;
    Ok(())
}

/// Compare the same seed across packing rules and available loss patterns.
fn paired_trials(setup: Setup) -> impl Iterator<Item = Trial> {
    let depth = Depth::Glide;
    let rate = matched_loss(depth, setup);
    let losses = [Loss::Partition, Loss::Independent].into_iter().take(
        if matches!(setup.control, Control::LocalOnly) {
            1
        } else {
            2
        },
    );
    (1..=12).flat_map(move |seed| {
        losses.clone().flat_map(move |loss| {
            [Policy::Freshest, Policy::Strongest, Policy::PeerSummary]
                .into_iter()
                .map(move |policy| Trial {
                    seed,
                    loss,
                    depth,
                    policy,
                    rate,
                    setup,
                })
        })
    })
}
