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

The gap between the two best rules was only 28–40 m in the table. Those are differences between the two columns, not differences calculated seed by seed.

## How much did the result vary by seed?

As a spot check, compare seeds 1–12 at 30% configured loss. For each seed, subtract the value-per-byte error from the freshest-first error. A positive difference favors value per byte. It won all 12 comparisons: the median improvement was **24 m**, and the middle half of the differences was **11–41 m**. This describes a small slice of the sweep, not how often either rule wins across all 100 seeds.

## Did the extra weight make the difference?

To isolate that feature, rerun the same 12 seeds at 30% loss with one change: readings from gliders still detecting the plume get a multiplier of 1.0 instead of 1.5. The rest of the value-per-byte rule stays the same. The other two rules give identical scores before and after the change, as expected.

| Comparison at 30% loss | Median improvement | Middle half | Wins / ties / losses |
| --- | ---: | ---: | ---: |
| Value per byte vs. freshest-first | +24 m | +11 to +41 m | 12 / 0 / 0 |
| Value per byte with the boost vs. without it | +1 m | −3 to +2 m | 7 / 0 / 5 |

The full value-per-byte rule helped consistently in this spot check. The added weight alone made little difference and sometimes made estimates worse. We did not repeat that check across the remaining seeds or loss rates. The [stock](data/sweep-30pct-stock.csv) and [no-boost](data/sweep-30pct-no-boost.csv) CSV files contain all 36 runs for each version of the spot check.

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

### Reproduce the spot check

Save a stock sweep for the first 12 seeds. In a disposable checkout, change only `INFORMED_MINORITY_BOOST` in `crates/shoal-protocol/src/node.rs` from `1.5` to `1.0`, then generate a second sweep. The sweep command also runs the other loss settings; the report below selects 30%.

```sh
# Stock checkout
SHOAL_SWEEP_SEEDS=12 SHOAL_SWEEP_OUT=output/stock.csv just sweep
python3 scripts/summarize_sweep.py output/stock.csv --loss 0.30

# Disposable checkout with only the multiplier changed
SHOAL_SWEEP_SEEDS=12 SHOAL_SWEEP_OUT=output/no-boost.csv just sweep
```

Put both files in the same output directory, then run:

```sh
python3 scripts/summarize_sweep.py output/stock.csv --loss 0.30 --no-boost output/no-boost.csv
```
