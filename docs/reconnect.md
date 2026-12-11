# When the fleet reconnects

This experiment asks what a glider should send first after a long outage. Run it separately from the reference sweep:

```sh
cargo run --locked -p shoal-sim --bin reconnect
```

## Setup

Six gliders sample on two prescribed tracks, three on each side of the domain. At minute 5, the partition cuts all cross-group links. At minute 20, the plume is replaced near the east group. At minute 40, cross-group links can carry frames again. All runs end at minute 60.

The independent-loss control has the same expected number of cross-group drops over the hour, among links in range. Its outages are scattered instead of concentrated around the plume change. Each policy gets the same eligible links and random draws for a given seed. The `flat` control uses horizontal range alone. The default `glide` profile reduces that range when two gliders are at different depths. They descend or climb at 0.125 m/s, turn at 400 m, and move horizontally at about 0.36–0.48 m/s. That makes the modeled paths slope about 15–19°, before the 3D renderer exaggerates depth. The depth penalty is a sensitivity model, not a prediction of the range of a real modem.

## What goes in a frame

- **Freshest:** send the newest readings from the last ten minutes.
- **Strongest:** send the highest concentrations from that same time window.
- **Peer summary:** spend six bytes on a fingerprint of recent observations. A sender uses its peers' latest fingerprints to guess which readings they may still need. A fingerprint match is a hint, not proof. The other rules can fit four readings; the summary rule can fit only three. Every frame still fits in 32 bytes.

## First result

With the slower glide profile, 35.8% of eligible cross-group frames got through in the partition runs, versus 35.3% under scattered loss (12 seeds per packing rule). The earlier, steeper dive cycle gave 43.9% and 43.3%, respectively. Under scattered loss, the west group had already found the new plume by minute 40. After a partition, the median recovery time was 40 seconds for all three rules. All 12 seeds reached the recovery threshold in each case.

The six-byte summary did not improve this recovery measure. In this setup the east sampler tracks all cross nearly the same patch. A useful follow-up would give the east gliders different observations, so the first frame after reconnect matters more.

## What to look for

`output/reconnect/comparison.csv` has one row per seed, loss pattern, depth model, and packing rule. Look at delivery counts first, then time to recover. Recovery starts when at least two of the three west gliders estimate the plume center within 1.5 km for three consecutive samples. An empty recovery time means the group did not meet that threshold by the end. Report missing estimates separately; they do not count as recovery.

Open `partition/reconnect.rrd` and `independent/reconnect.rrd` under `output/reconnect/` in Rerun. The two recordings use the same seed, packing rule, and depth model. Jump to the source move and the return of contact. The accompanying `contacts.csv` records every reception attempt; `estimates.csv` has each glider's position, modeled dive depth, and estimate by group and time. The full comparison contains 144 runs.

To reproduce the earlier, steeper dive cycle, run `cargo run --locked -p shoal-sim --bin reconnect -- --legacy`. It writes to `output/reconnect-legacy/` without replacing the current results. [The Rerun page](../site/index.html) also links to the archived paired recording.

The tracks are prescribed so the experiment isolates communication. It does not model how steering in response to the new estimate would change the tracks or assess performance at sea.

## A 3D replay

[Open the interactive replay](../site/reconnect-viewer.html). The two recordings share the same moving camera and clock. Use the timeline to jump to the plume move or reconnect, drag to orbit, or switch to a top-down view. The scores show the median west-group error among gliders with an estimate, the count without one, and time to recovery. On mobile, switch between the two recordings without moving the time cursor.

The depth is part of the link experiment. Plume concentration is still two-dimensional, so draw it on a labeled horizontal plane rather than filling the water column with data the model never generated. The 3D page reads those recorded positions, depths, estimates, and links. Rebuild its compact browser data with `python3 scripts/pack_reconnect_viewer.py` after generating the experiment.
