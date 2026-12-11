<a id="navigation-drift"></a>

# Dead-Reckoning Drift

A glider can measure a chemical concentration correctly and still put it in the wrong place on a map. It gets a GPS fix at the surface. Once underwater, it has to estimate how far it's traveled since that fix. That's dead reckoning. If it misses how much the current has carried it, the coordinates it sends with each reading will be off too. [Woods Hole Oceanographic Institution](https://www.whoi.edu/oceanus/feature/robots-to-the-rescue/) describes this problem in field operations.

## What changes

Three gliders follow the same tracks for three hours. Each measures the concentration in the water it actually crosses. The gliders send readings using Shoal's regular frame format and run its usual plume estimator. The comparison holds the plume, tracks, concentrations and broadcast order fixed. All frames get through immediately, so a lost message cannot explain any difference.

- **Perfect position:** Each glider tags samples with its true position. This is the control and matches the original simulation's position assumption.
- **Launch fix only:** Each glider starts at its true position, then integrates motion through the water without accounting for the current.
- **Hourly fixes:** The same dead reckoning, reset to the true position once per hour. This is an ideal position fix; the Rust experiment does not simulate surfacing or a GPS receiver. It does not revise the coordinates on old readings.

## What happened

In this run, the gliders with only a launch fix ended less than 42 m apart in their plume estimates, but those estimates were 1.60 km from the true center on average. With perfect positions, the final mean error was 0.33 km. The gliders agreed in both runs. You couldn't tell which group was closer by looking at how tightly their estimates clustered.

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

## Does the result survive different position errors?

Keep the actual tracks, plume, and contact schedule fixed. Instead of tying the position errors to one current field, impose a 0.15 m/s error in the reported velocity. It accumulates to a 1.62 km position error per glider after three hours. Compare gliders drifting in the same direction with gliders drifting in three directions 120° apart. Repeat both cases after rotating the imposed errors by 90°.

| Direction of imposed errors | Final mean plume location error | Largest separation between final estimates |
| --- | ---: | ---: |
| All east | 1.70 km | 39 m |
| All south | 1.51 km | 40 m |
| 120° apart, starting east | 1.66 km | 23 m |
| 120° apart, starting south | 1.75 km | 1 m |

Different error directions did not make the fleet disagree at the end of these runs. The gliders still traded and reused the same mistagged observations. Trading readings can bring the estimates together even when the position errors that produced those readings point different ways. This does not show that agreement is always tight; it shows that agreement is not a check against the true location.

## What if a GPS fix is noisy?

Run the hourly-fix case again, with an exact launch position and a fresh, independent random offset for each glider at each later fix. Draw each offset uniformly inside a 10 m or 50 m disk. These radii are test inputs, not claims about GPS performance.

| Hourly fix | Mean plume location error over the run |
| --- | ---: |
| Exact | 560 m |
| 10 m disk, 32 trials | 561 m median (559–563 m) |
| 50 m disk, 32 trials | 560 m median (552–573 m) |

Even the noisiest modeled fixes helped in this setup: the launch-only case averaged 911 m. At the first fix the worst glider position error had been about 613 m; adding up to 50 m of fix error still left the fleet's plume error close to 753 m at that instant. The old sample tags were still in use.

```sh
cargo run --release --locked -p shoal-sim --bin navigation_drift -- --sensitivity
```

The command writes one row per condition and random seed to `output/navigation-drift/sensitivity.csv`. It uses the same codec and estimator as the replay and does not replace the original recording or sample CSV.

## Limits

The original replay assumes exact fixes and a glider that knows its own motion through the water but has no estimate of the current. The extra cases impose different error directions and bounded GPS noise without changing the sampled water. They do not model different oceans, correlated fix errors, or missed fixes. It tests what bad coordinates do to a shared picture. It does not predict GPS error, model vertical motion or navigation sensors, test steering with a bad fix, or change the reference and reconnect replays.
