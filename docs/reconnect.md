# When the fleet reconnects

In the six-glider experiment, a sustained blackout left the west group behind when contact returned at 40:00. Scattered loss let about the same share of in-range frames through over the hour, but the west group had already caught up. The six-byte peer summary did not shorten recovery compared with either simpler rule in this setup. The [twelve-glider sweep](results.md) asks a separate question about error over a longer run.

To reproduce this experiment:

```sh
cargo run --release --locked -p shoal-sim --bin reconnect
```

## Setup

Six gliders sample on two prescribed tracks, three on each side of the domain. At minute 5, the blackout (a network partition) cuts all cross-group links. At minute 20, a replacement plume appears near the east group. At minute 40, cross-group links can carry frames again. All runs end at minute 60. The reset is a deliberate stress test: both groups must discard an outdated picture of the plume, so the experiment can isolate when new readings reach the west. The [plume-history study](passive-plume.md) looks at the physical effect this reset leaves out: material already released stays in the water.

The independent-loss control has the same expected number of cross-group drops over the hour, among links in range. Its outages are scattered instead of concentrated around the plume change. Each policy gets the same eligible links and random draws for a given seed. The `flat` control uses horizontal range alone. The default `glide` profile reduces that range when two gliders are at different depths. They descend or climb at 0.125 m/s, turn at 400 m, and move horizontally at about 0.36–0.48 m/s. That makes the modeled paths slope about 15–19°, before the 3D renderer exaggerates depth. The depth penalty is a sensitivity model, not a prediction of the range of a real modem.

## What goes in a frame

- **Freshest:** send the newest readings from the last ten minutes.
- **Strongest:** send the highest concentrations from that same time window.
- **Peer summary:** spend six bytes on a fingerprint of recent observations. A sender uses its peers' latest fingerprints to guess which readings they may still need. A fingerprint match is a hint, not proof. The other rules can fit four readings; the summary rule can fit only three. Every frame still fits in 32 bytes.

## First result

With the slower glide profile, 35.8% of eligible cross-group frames got through in the partition runs, versus 35.3% under scattered loss (12 seeds per packing rule). The earlier, steeper dive cycle gave 43.9% and 43.3%, respectively. In all 12 seeds for each packing rule, the west group already met the recovery criterion at minute 40 under scattered loss. It took 40 more seconds after the blackout in every seed.

The peer summary used six of the 32 bytes and carried one fewer reading. It had no payoff on this recovery measure. One likely reason: the east gliders crossed nearly the same patch, so even a simple sending rule could pass along a useful reading. To test that explanation, move the eastern tracks apart and see whether the summary helps when different gliders bring back genuinely different readings.

## What to look for

`output/reconnect/comparison.csv` has one row per seed, loss pattern, depth model, and packing rule. Look at delivery counts first, then time to recover. Recovery starts when at least two of the three west gliders estimate the plume center within 1.5 km for three consecutive samples. Two gliders make a majority; three samples screen out a brief correct estimate. The clock score uses the first sample of that streak. Since samples are 10 seconds apart, the third sample confirms it 20 seconds later. The 1.5 km radius is a scoring convention for this synthetic experiment, not a mission requirement or a field-calibrated tolerance. An empty recovery time means the group did not meet that threshold by the end. Missing estimates do not count as recovery.

### Does the cutoff change the example?

Rescoring the published pair (seed 1, peer summary, glide profile) gave 40 seconds after contact returned for the blackout and 0 seconds for scattered loss under all five definitions below. Zero means the condition held from the 40:00 sample. These checks apply to the replay pair only; the 12-seed summary above uses the original definition.

| Radius | Consecutive samples | Blackout | Scattered loss |
| ---: | ---: | ---: | ---: |
| 1,000 m | 3 | 40 s | 0 s |
| 1,500 m | 3 | 40 s | 0 s |
| 2,000 m | 3 | 40 s | 0 s |
| 1,500 m | 1 | 40 s | 0 s |
| 1,500 m | 5 | 40 s | 0 s |

Run `python3 scripts/reconnect_thresholds.py site/reconnect-replay.json` against the checked-in replay (coordinates rounded to 0.1 m) to reproduce the table.

Open `partition/reconnect.rrd` and `independent/reconnect.rrd` under `output/reconnect/` in Rerun. The two recordings use the same seed, packing rule, and depth model. Jump to the source move and the return of contact. The accompanying `contacts.csv` records every reception attempt; `estimates.csv` has each glider's position, modeled dive depth, and estimate by group and time. The full comparison contains 144 runs.

To reproduce the earlier, steeper dive cycle, run `cargo run --release --locked -p shoal-sim --bin reconnect -- --legacy`. It writes to `output/reconnect-legacy/` without replacing the current results. [The Rerun page](../site/index.html) also links to the archived paired recording.

The tracks are prescribed so the experiment isolates communication. It does not model how steering in response to the new estimate would change the tracks or assess performance at sea.

## A 3D replay

[Open the interactive replay](../site/reconnect-viewer.html). The two recordings share the same moving camera and clock. Use the timeline to jump to the plume move or reconnect, drag to orbit, or switch to a top-down view. The scores show the median west-group error among gliders with an estimate, the count without one, and time to recovery. On mobile, switch between the two recordings without moving the time cursor.

The 3D replay exaggerates depth 4× so the dives are easier to see. The plume marker sits on a reference plane because the model does not calculate concentration through the water column. The 3D page reads those recorded positions, depths, estimates, and links. Rebuild its compact browser data with `python3 scripts/pack_reconnect_viewer.py` after generating the experiment.
