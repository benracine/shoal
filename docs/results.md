# Results

When contact returns, the west gliders are waiting for a reading they don’t have. But a sender has only 32 bytes. Which readings should it include? Over the longer sweep, packing by estimated value per byte beat sending the newest readings by a small margin. Both outperformed a fixed rotation.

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
| 0% | 1,189 m | 1,219 m | 2,208 m |
| 10% | 1,188 m | 1,217 m | 2,166 m |
| 30% | 1,191 m | 1,221 m | 2,129 m |
| 50% | 1,193 m | 1,226 m | 2,039 m |

[Download the per-run CSV for all 1,200 cases](https://raw.githubusercontent.com/benracine/shoal/main/docs/data/sweep.csv). The [100-seed rerun](https://github.com/benracine/shoal/actions/runs/48709178591) did not reproduce the earlier chart’s exact values. This table and the current chart are built from the linked rows. The ordering stayed the same.

## How much did the result vary by seed?

At each loss rate, compare the two best rules using runs with the same seed. Value per byte beat freshest-first in 84 to 86 of the 100 comparisons, depending on the loss rate. At 30% loss it won 86 times. The median improvement was **18 m**, and the middle half of differences ran from about **6 to 40 m**. The paired advantage was consistent but small.

## Did the extra weight make the difference?

To isolate that feature, rerun the same 12 seeds at 30% loss with one change: readings from gliders still detecting the plume get a multiplier of 1.0 instead of 1.5. The rest of the value-per-byte rule stays the same. The other two rules give identical scores before and after the change, as expected.

| Comparison at 30% loss | Median improvement | Middle half | Wins / ties / losses |
| --- | ---: | ---: | ---: |
| Value per byte vs. freshest-first | +24 m | +11 to +41 m | 12 / 0 / 0 |
| Value per byte with the boost vs. without it | +1 m | −3 to +2 m | 7 / 0 / 5 |

The full value-per-byte rule helped consistently in this spot check. The added weight alone made little difference and sometimes made estimates worse. We did not repeat that check across the remaining seeds or loss rates. The [stock](data/sweep-30pct-stock.csv) and [no-boost](data/sweep-30pct-no-boost.csv) CSV files contain all 36 runs for each version of the spot check.

## Location error and time in the plume

Recovery asks whether gliders found the new center after one event. The longer sweep answers what their estimates look like over the entire trip. Its original location score substitutes the center of the area when a glider has no estimate. The per-run exports now also report the share of samples with an estimate, plus the median and 90th-percentile error among only those estimates. Compare availability with both error columns; sending nothing should not look good just because unavailable samples disappear from an error calculation.

In the same 12-seed spot check at 30% loss, the lowest typical error did not mean a lower upper tail or much more time in the plume. These are medians across twelve seeds of the per-run measures below. Time in the plume means the fraction of tracker samples classified as tracking by the modeled detector, not a measured probability of detection or a result for all gliders.

| Packing rule | Location error (run median) | Location error (run 95th percentile) | Tracker time in plume |
| --- | ---: | ---: | ---: |
| Value per byte | 1,139 m | 5,292 m | 24.9% |
| Freshest first | 1,192 m | 5,287 m | 24.7% |
| Round-robin | 2,145 m | 6,398 m | 19.7% |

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

### Export all 1,200 rows in chunks

`just sweep` still runs all 100 seeds by default. For a long run, build once and run it in smaller seed slices. For example, `SHOAL_SWEEP_FIRST_SEED=1 SHOAL_SWEEP_SEEDS=10 SHOAL_SWEEP_OUT=output/parts/01.csv just sweep` covers seeds 1–10. Repeat starting at 11, 21, and so on to 91, with a distinct output name per slice. Run `python3 scripts/merge_sweep.py output/sweep.csv output/parts/*.csv` to assemble the complete table; missing or duplicate run keys are errors. Plot that CSV with `just chart`. CSV and Parquet inputs use the same exact across-seed median.
