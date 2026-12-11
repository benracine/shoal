# Results

Value per byte gave the lowest median plume error at all four loss settings in the main sweep. Freshest-first was close. Round-robin was well behind both.

## What the comparison measures

The sweep used the same [scenario](scenario.md) and the same 100 seeds for each of three packing rules at each of four configured frame loss rates: 1,200 runs. A run's score is the median distance from a glider's estimate to the true plume center, across gliders and recorded ticks. Each number below is the median of those run scores across seeds. Lower is better. At 0% configured loss, range limits and corruption still apply.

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

## Reproduce the main sweep

Run `just sweep` to write `output/sweep.csv` and `output/sweep.parquet`, with one row per seed, loss rate, and packing rule. Run `just chart` to rebuild the figure, or [open the published chart](../site/ops.html).
