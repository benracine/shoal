# Navigation drift

A glider can get a GPS fix at the surface. While it is underwater, it estimates where it is from the last fix and how far it thinks it has traveled. This is called dead reckoning. When the glider underestimates the current, both its position and the locations it attaches to water samples can be wrong. [Woods Hole Oceanographic Institution](https://www.whoi.edu/oceanus/feature/robots-to-the-rescue/) describes this problem in field operations.

## What changes

Three gliders follow the same tracks for three hours. Each measures the concentration in the water it actually crosses. The gliders send readings using Shoal's regular frame format and run its usual plume estimator. The comparison holds the plume, tracks, concentrations and broadcast order fixed. All frames get through immediately, so a lost message cannot explain any difference.

- **Perfect position:** Each glider tags samples with its true position. This is the control and matches the original simulation's position assumption.
- **Launch fix only:** Each glider starts at its true position, then integrates motion through the water without accounting for the current.
- **Hourly fixes:** The same dead reckoning, corrected to the true position once per hour. That correction does not retroactively move an old reading.

## What happened

In this run, the gliders with only a launch fix ended less than 42 m apart in their plume estimates, but those estimates were 1.60 km from the true center on average. With perfect positions, the final mean error was 0.33 km. The gliders agreed in both cases; agreement alone could not tell which picture was closer.

![At 03:00:00, launch-only estimates are at most 42 meters apart and 1.60 kilometers from the true plume center on average. With perfect positions, the mean error is 0.33 kilometers.](images/navigation-drift-still.svg)

At the first hourly fix, the worst position error fell from 613 m at the preceding sample to zero. The group’s mean plume error at the fix was still 753 m. Changes to new readings gradually help the shared picture. A GPS fix cannot move a measurement that already carries the wrong coordinates.

| Position available to each glider | Worst position error during the run | Mean plume error during the run |
| --- | ---: | ---: |
| Perfect position | 0 m | 382 m |
| Launch fix only | 1,769 m | 911 m |
| Hourly fixes | 613 m | 560 m |

Mean plume error averages 541 sample times for each of the three gliders. All supplied an estimate at all 1,623 glider samples per condition. These numbers describe one prescribed track and current field, not what to expect at sea.

## How to read the replay

At **01:00:00**, the reported glider positions jump to the true positions, but the plume estimate stays about 753 m from the true center. The fix changes where the next sample is placed; it does not correct the coordinates on old samples. For a finished recording and its source data, see [Shoal in five minutes](walkthrough.md#1-can-the-fleet-agree-and-still-be-wrong). To regenerate the replay locally:

```sh
cargo run --locked -p shoal-sim --bin navigation_drift
```

Open `output/navigation-drift/navigation-drift.rrd` in Rerun. On the map, blue marks the actual gliders and orange marks where their navigators think they are in the hourly-fix run. Green marks the true plume center; yellow marks the gliders' estimates. Step through 01:00:00 or 02:00:00. The orange dots snap back to the blue dots, but readings exchanged before the fix keep their old tags.

The plots compare three different quantities: how far off the worst glider position is, the average distance from each available plume estimate to the true center, and the largest distance between any two available plume estimates. That last distance measures agreement. It can be small while the fleet's estimates are all wrong. The companion `samples.csv` gives each glider's values rather than only the fleet summaries. A blank field means the estimate was unavailable.

## Limits

This experiment assumes an exact fix and a glider that knows its own motion through the water but has no estimate of the current. It tests what bad coordinates do to a shared picture. It does not predict GPS error, model vertical motion or navigation sensors, test steering with a bad fix, or change the reference and reconnect replays.
