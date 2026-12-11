<a id="when-the-fleet-reconnects"></a>

# Network Partition vs. Independent Loss

The two runs deliver roughly the same share of messages over an hour. They deliver them at different times. After a blackout, the west gliders need another 40 seconds to catch up. With messages lost here and there instead, the west gliders have already caught up by the time the blackout would have lifted. The six-byte peer summary used in these runs did not close that gap. See the implementation note below before comparing packing rules.

To reproduce this experiment:

```sh
cargo run --release --locked -p shoal-sim --bin reconnect
```

## Setup

Six gliders sample on two prescribed tracks, three on each side of the domain. At minute 5, the blackout (a network partition) cuts all cross-group links. At minute 20, a replacement plume appears near the east group. At minute 40, cross-group links can carry frames again. All runs end at minute 60. The reset is a deliberate stress test: the water field changes immediately, but the nodes keep their old observations. That lets the experiment isolate what happens when one group has newer readings than the other. The [Tracer Persistence After a Source Switch](passive-plume.md) looks at the physical effect this reset leaves out: material already released stays in the water.

The independent-loss control has the same expected number of cross-group drops over the hour, among links in range. Its outages are scattered instead of concentrated around the plume change. Each policy gets the same eligible links and random draws for a given seed. The `flat` control uses horizontal range alone. The default `glide` profile reduces that range when two gliders are at different depths. They descend or climb at 0.125 m/s, turn at 400 m, and move horizontally at about 0.36–0.48 m/s. That makes the modeled paths slope about 15–19°, before the 3D renderer exaggerates depth. The depth penalty is a sensitivity model, not a prediction of the range of a real modem.

## Why a ten-second slot?

The [channel helper](../crates/shoal-sim/src/channel.rs) calculates payload time at 80 bit/s: 3.2 seconds for 32 bytes, plus travel time in water. The [WHOI modem](https://acomms.whoi.edu/micro-modem/) lists 3.9 seconds for its rate-0 packet, or 5 seconds with cycle initiation. The reference simulator queues an arrival after payload time and travel time. This experiment records that nominal arrival time using horizontal separation, but [applies a successful reception at the send slot](../crates/shoal-sim/src/bin/reconnect.rs), after taking that slot's sample. The next estimate can therefore use it. The recovery comparison is on a ten-second grid; it does not test modem timing, interference, or whether a frame would make a particular real-world deadline.

## What goes in a frame

- **Freshest:** send the newest readings from the last ten minutes.
- **Strongest (recorded implementation):** the [policy](../crates/shoal-sim/src/bin/reconnect.rs) sorts the wire level highest first. The [codec's concentration mapping](../crates/shoal-protocol/src/quant.rs) gives higher levels to weaker readings, so the published runs did not test a strongest-concentration policy.
- **Peer summary:** spend six bytes on a fingerprint of recent observations. A sender uses its peers' latest fingerprints to guess which readings they may still need. A fingerprint match is a hint, not proof. The other rules can fit four readings; the summary rule can fit only three. Every frame still fits in 32 bytes. Its score also increases with the encoded level when age and peer knowledge are held fixed. Both findings apply to the reconnect binary; the twelve-glider value-per-byte policy scores decoded concentration separately.

## First result

With the slower glide profile, 35.8% of eligible cross-group frames got through in the partition runs, versus 35.3% under scattered loss (12 seeds per packing rule). The earlier, steeper dive cycle gave 43.9% and 43.3%, respectively. In all 12 seeds for each packing rule, the west group already met the recovery criterion at minute 40 under scattered loss. It took 40 more seconds after the blackout in every seed.

The recorded peer-summary implementation used six of the 32 bytes and carried one fewer reading. It did not improve this recovery measure. That result does not establish how a corrected strongest-first rule or a corrected peer-summary score would perform.

### The same hour looked different around each event

For the published pair, these are successful cross-group receptions divided by eligible ones, grouped by send time. A frame sent exactly at 20:00 or 40:00 belongs to the bin after that boundary.

| Interval | Blackout | Scattered loss |
| --- | ---: | ---: |
| 18:00–20:00 | 0 / 35 | 12 / 35 |
| 20:00–22:00 | 0 / 32 | 7 / 32 |
| 38:00–40:00 | 0 / 20 | 9 / 20 |
| 40:00–42:00 | 19 / 19 | 9 / 19 |

Look at the two minutes after the plume moves: there are seven successful cross-group receptions in the scattered-loss run, and none in the blackout. The table counts traffic in both directions. It doesn't tell us how many messages brought the west group something new.

### A snapshot is not the whole run

Both conditions had an estimate at every west-glider sample in the showcased hour, so substituting the center of the area for unavailable estimates leaves these two medians unchanged. The 90th percentile reports a tail the median can hide.

| Whole recorded hour | Blackout | Scattered loss |
| --- | ---: | ---: |
| West estimates available | 100% | 100% |
| Median west estimation error | 446 m | 209 m |
| 90th-percentile west estimation error | 3,968 m | 439 m |
| Time with fewer than two estimates within 1.5 km | 20 min 40 s | 3 min 40 s |

From 40:00 to 42:00 the last row becomes 40 s versus 0 s. The 40:00 frame illustrates the gap at that moment; this interval count shows how long the group stayed outside the scoring radius. In a run with fewer than two estimates available, intervals are reported separately as unavailable, not as accurate or inaccurate. These numbers represent the one published pair, not the sweep.

Run `python3 scripts/reconnect_evidence.py site/reconnect-replay.json --contacts output/reconnect` to reproduce the tables using the replay and the generated contact CSVs.

## What to look for

`output/reconnect/comparison.csv` has one row per seed, loss pattern, depth model, and packing rule. Look at delivery counts first, then time to recover. Recovery starts at the first of three consecutive samples for which at least two of the three west estimates are within 1.5 km. The pair need not be the same at every sample. Two gliders make a majority; three samples screen out a brief correct estimate. The clock score uses the first sample of that streak. Since samples are 10 seconds apart, the third sample confirms it 20 seconds later. The 1.5 km radius is a scoring convention for this synthetic experiment, not a mission requirement or a field-calibrated tolerance. An empty recovery time means the group did not meet that threshold by the end. Missing estimates do not count as recovery.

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

## Does forty seconds generalize?

No. The default 40 seconds came from the tracks and the order in which gliders could send. Rotate ownership of the 10-second slots without moving the outage, plume switch, or sample clock. Across twelve seeds and all three packing rules, each rotation gave the listed time after the blackout. Scattered loss already met the criterion when contact returned for all six rotations. Recompute the matched scattered loss probability each time because the rotation changes which links are in range during the cut.

| First sender in slot rotation | West 1 | West 2 | West 3 | East 1 | East 2 | East 3 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Blackout recovery | 40 s | 30 s | 20 s | 10 s | 10 s | 50 s |
| Scattered-loss recovery | 0 s | 0 s | 0 s | 0 s | 0 s | 0 s |

Timing the plume change differently can reverse the comparison. With the default slot order, if the plume moves at 02:00, both conditions have caught up by 40:00. When it moves at 39:00, the median is 40 seconds after the blackout versus 395 seconds with scattered loss across the seed/policy combinations. Here the blackout lifted entirely at 40:00, while scattered loss continued. With all peer receptions blocked and the plume moving at the original 20:00, none of the west groups recovered by 60:00.

Run `cargo run --release --locked -p shoal-sim --bin reconnect -- --sensitivity` to generate `output/reconnect-sensitivity/comparison.csv`. It records one row per control, seed, policy, and loss pattern without replacing the default recording. The recovery clock starts at the later of the plume move and the return of contact, so a correct estimate of the old source does not count as finding a plume that has yet to move.

### Other model checks

Each row changes one assumption in the glide-profile experiment and keeps the 12 seeds, three packing rules, and 20:00 source switch. The first group is the one that started near the old source. Changing that group’s physical tracks does not reflect the simulated current field.

| Change | Explanation | Median after blackout | Median with other loss |
| --- | --- | ---: | ---: |
| Swap group tracks | Gliders in the first group sample the east tracks; the plume moves west. | 60 s | 0 s |
| Soft range | Delivery tapers linearly from 4.5 to 5.5 km of separation plus depth penalty. | 90 s | 0 s |
| Minute-long bursts | Instead of independent drops, cross-group links share one loss draw per minute. | 40 s | 0 s |

Fixed transmission offsets of 0–2 seconds, a four-cell observation grid, a shorter or longer sending window (5 or 20 minutes), and changes to the peer-summary age term (half weight at 2.5 or 10 minutes) all retained the default 40 s versus 0 s for this recovery score. Those checks vary what was sent or when; they do not verify the estimator under coarser sensors or real modem timing errors.

The taper drops additional traffic under both conditions: about 21.7% of cross-group links with a nonzero chance of delivery get through. The burst comparison matches expected losses, not exactly how many each seed happened to draw. These are sensitivity cases in a synthetic model, not measurements of acoustic range or outages at sea.

### Loss and corruption are different

This reconnect experiment removes reception opportunities. It does not inject bit errors into packets it delivers. The Acoustic Frame Packing study separately models a single-bit flip in 2% of frames that survive its range and drop rules. Protocol tests deliberately damage encoded frames and check rejection; that verifies the checksum behavior, not the 2% model input or an error rate for an actual acoustic channel.

## A 3D replay

[Open the interactive replay](../site/reconnect-viewer.html). The two recordings share the same moving camera and clock. Use the timeline to jump to the plume move or reconnect, drag to orbit, or switch to a top-down view. The scores show the median west-group error among gliders with an estimate, the count without one, and time to recovery. On mobile, switch between the two recordings without moving the time cursor.

The 3D replay exaggerates depth 4× so the dives are easier to see. The plume marker sits on a reference plane because the model does not calculate concentration through the water column. The 3D page reads those recorded positions, depths, estimates, and links. Rebuild its compact browser data with `python3 scripts/pack_reconnect_viewer.py` after generating the experiment.
