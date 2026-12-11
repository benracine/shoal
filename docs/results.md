# Results

Value per byte gave the lowest median plume error at all four loss settings in the main sweep. Freshest-first was close. Round-robin was well behind both.

## Which runs answer which question?

| Runs | Question |
| --- | --- |
| Twelve-glider reference and 100-seed sweep | Which way of packing the same 32-byte message keeps estimates closest to the plume over 12 hours? |
| [Six-glider reconnect](reconnect.md) | Does the timing of lost messages change how long the west group takes to recover? |
| [Three-glider navigation drift](navigation-drift.md) | Can the gliders agree and still be wrong because they mislabel where they sampled? |
| [Passive plume](passive-plume.md) | What remains of an old release after a source moves? This comparison studies the tracer field, not fleet behavior. |

## What the comparison measures

The sweep used the same [scenario](scenario.md) and the same 100 seeds for each of three packing rules at each of four configured frame loss rates: 1,200 runs. A run's score is the median distance from a glider's estimate to the true plume center, across gliders and recorded ticks. When a glider has no estimate, the score uses the center of the simulated area as its default guess. Each number below is the median of those run scores across seeds. Lower is better. At 0% configured loss, range limits and corruption still apply.

| Configured frame loss | Value per byte | Freshest-first | Round-robin |
| --- | ---: | ---: | ---: |
| 0% | 1,138 m | 1,178 m | 2,217 m |
| 10% | 1,137 m | 1,174 m | 2,133 m |
| 30% | 1,145 m | 1,173 m | 2,202 m |
| 50% | 1,154 m | 1,192 m | 2,141 m |

Value per byte led freshest-first by only 28–40 m. The table does not show how much results varied by seed, and the sweep did not test the extra weight given to readings from gliders still detecting the plume in isolation. These are findings from this simulated fleet and ocean, not field measurements.

## What the follow-up experiments found

- [When the fleet reconnects](reconnect.md): After a sustained split, median recovery took 40 seconds in this setup for all three packing rules. The six-byte summary did not shorten recovery.
- [Navigation drift](navigation-drift.md): In the launch-only run, the gliders' final estimates agreed to within 42 m while averaging 1.60 km from the true plume center. Agreement was a poor proxy for accuracy.
- [When the plume source moves](passive-plume.md): Ten minutes after the source switched, the same probe read 129 mg/m² when the old tracer was retained and 25 mg/m² when it was cleared. The difference was tracer already in the water.

## What is grounded in field practice?

| Kind | Examples |
| --- | --- |
| Externally grounded | The [WHOI Micro-Modem](https://acomms.whoi.edu/micro-modem/) motivated the 80 bit/s, 32-byte link. A constant 1.5 km/s is a representative sound-speed approximation. These are reference values, not a modem calibration. |
| Chosen for these experiments | Tracker and sampling paths, current and plume, configured drop rates, a sound speed that stays constant with depth, range cutoffs, the depth penalty on reconnect links, and the recovery threshold. |
| Not modeled or validated here | How a real modem performs in a measured ocean, how vertical mixing changes concentration, and how gliders would steer to pursue a plume in the reconnect runs. |

See [Research](research.md) for parameter sources. The results test what follows from the stated assumptions; they do not predict field performance.

## Reproduce the main sweep

Run `just sweep` to write `output/sweep.csv` and `output/sweep.parquet`, with one row per seed, loss rate, and packing rule. Run `python3 scripts/summarize_sweep.py output/sweep.csv` to reproduce the matched-seed comparison. Use `just chart` to rebuild the figure, or [open the published chart](../site/ops.html).
