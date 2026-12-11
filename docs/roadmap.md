# Roadmap

What is next after the shipped baseline, and what stays deferred. Tracked on GitHub as [next](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Anext), [later](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aopen+label%3Alater), and closed [done](https://github.com/benracine/shoal/issues?q=is%3Aissue+is%3Aclosed+label%3Adone). The fleet itself lives in [architecture](architecture.md) and [scenario](scenario.md); normative "shall" statements in [requirements](../requirements/).

## Shipped (baseline)

The reference sim, channel, shared picture, three packing strategies (including informed-minority boost on value-per-byte), plume handoff, hosted Rerun playback, and the 100-seed README chart are in.

## Next

- [ ] **Decisions:** fill in the three ADR drafts ([#2](https://github.com/benracine/shoal/issues/2))

## Later, maybe

See [Architecture · deferred](architecture.md#deferred). Thin footholds already landed where noted.

- [ ] **Depth:** glider yo-yo sensing; one extra byte per observation ([#4](https://github.com/benracine/shoal/issues/4))
- [ ] **Modem sound:** short pitch-shifted clips of a WHOI Rate-0 style packet in the Rerun timeline
- [ ] **Mission ops (React):** grow the Pages [Results](../site/ops.html) board into a React console over the event log / Parquet
- [ ] **Current-aware steering:** wire [`shoal-environment::route`](../crates/shoal-environment/src/route.rs) into surveyor / dive planning and show the path in Rerun (Sofar-style route cost)

## Physical model and measurement backlog

The existing runs are useful controls, not sea-trial replicas. Keep the current inputs and recordings available before changing a model. Change one assumption at a time, publish what changed, and carry the comparison through to the score a reader sees. The first two changes to try are retaining tracer in the fleet experiment and replacing the synthetic loss draw with a field-derived sequence.

### First: defects and limits in the current evidence

| Priority | Change | Check before replacing a result |
| ---: | --- | --- |
| 1 | **Correct the reconnect concentration rankings (implemented).** The current reconnect run uses decoded concentration. The twelve-glider value-per-byte implementation is separate. | Tested unequal concentrations at equal age and reran the current pair and timing comparisons. The archived fast-dive replay keeps the original ordering. |
| 2 | **Reconnect now applies frames at nominal arrival.** The [reference engine](../crates/shoal-sim/src/run.rs) and the [reconnect experiment](../crates/shoal-sim/src/bin/reconnect.rs) both defer successful deliveries until arrival. The browser still groups transmissions by send slot. | Regression: a frame one millisecond late cannot change the sample; an exactly tied arrival can. Export the first affected estimate separately in a future recording. |
| 3 | **Separate new-to-receiver data from newly measured data.** The browser recording carries counts of newly inserted observations, not their observation times. | Export the minimum age information necessary to show what first arrived, how old it was, and which estimate used it. Check that unobserved values are displayed as unknown. |
| 4 | **Put main results on more than one ocean realization.** A hundred random seeds do not vary the underlying plume or ocean model. | Hold the sending rules fixed across distinct flow and source regimes. Report the paired effect and failures by regime, not only a pooled median. |

### Plume and ocean

| Priority | Physical gap | Proposed test |
| ---: | --- | --- |
| 5 | **The old plume vanishes at a source switch.** The passive study keeps old releases, but the normal fleet field replaces them. | Replay the same glider tracks against both fields. Compare the concentration seen on each track, old/new source contributions, and the resulting estimates. |
| 6 | **The reference plume widens without diluting.** [Environment](../crates/shoal-environment/src/lib.rs) holds peak amplitude fixed as each Gaussian widens. With no added tracer, that would increase the integrated amount. | Use explicit releases with a conserved mass budget. Verify that integrated mass changes only with release or a modeled sink and that the peak of a spreading passive release falls. |
| 7 | **Concentration has no depth in the fleet runs.** The reconnect gliders dive, but the water sampler takes only east and north. In the Monterey Bay dye experiment, the tracer was in a stratified layer. | Add one vertical tracer profile. Compare known crossings on descent and ascent; a glider that never crosses the layer should not detect it. |
| 8 | **One steady eddy drives every run.** It has no tides, vertical current shear, or changing background flow. | Add a controlled time-varying flow, then compare against a documented ocean profile or current series. Keep observations at their measured depth; do not substitute surface current for a submerged current. |
| 9 | **The reference patches travel as one rigid figure.** They keep fixed offsets and overlap by taking the maximum. The passive study adds concentration and can stretch patches only in a separate shear check. | Start with two passive releases under linear shear. Check additive overlap, changing orientation, and conservation against the analytic case before trying measured flow. |
| 10 | **A single known center is the whole scoring target.** A patchy field can have a high reading far from the center of mass, or multiple useful regions. | Alongside center error, score measured concentration at withheld locations, plume width, and the share of a thresholded plume mapped. Check that a good center with bad coverage cannot pass alone. |
| 11 | **The domain has no coast, seabed or open boundaries.** The reference glider flips its heading at the square edges. | Add a simple bathymetric boundary plus an outflow control. Confirm gliders do not collide with the bottom and that leaving water or tracer is handled explicitly rather than reflected by default. |

### Acoustics and timing

| Priority | Physical gap | Proposed test |
| ---: | --- | --- |
| 12 | **Packet losses are usually independent.** The one-minute correlated control is synthetic and drops cross-group traffic together. Sea-trial records show persistence in the success or failure of individual links. | Compare a published field-derived reception model or trace with an order-shuffled version at the same mean loss. Keep paths and sending rules fixed. Report time to new data and the longest stale intervals. |
| 13 | **Range is a fixed cutoff with an ad hoc depth term.** Reconnect adds six times the absolute depth difference to horizontal separation; this is not slant range or transmission loss. | Separate propagation distance from reception probability. Check sensitivity against published measured cases, including cases where a closer path is worse than a farther one. |
| 14 | **Sound speed does not vary with depth.** Refraction, bottom interaction, surface reflections and multipath are absent. | Start with a measured sound-speed profile and a range/depth reception table. Compare which links disappear against a constant-speed, no-refraction control; add a propagation solver only if the result depends on it. |
| 15 | **32 bytes describe the payload budget, not wire time.** The reference uses 3.2 s of payload time; WHOI lists 3.9 s for the corresponding packet and 5 s with cycle initiation. | Add an explicit modem profile, propagation and turn-around. Check that a scheduled packet fits at the worst eligible range, then vary timing instead of assuming slots always clear. |
| 16 | **The clock and channel are shared perfectly.** Slots are centrally scheduled in the simulator; the offset check doesn't simulate independently drifting clocks or missed scheduling updates. | Inject bounded clock error and failed timing updates. Count overlapping receptions and compare effective delivery with and without guard time. |
| 17 | **Listening and sending have no energy price.** The simulator lets every eligible receiver listen on each peer's turn without reducing endurance. | Compare continuous listening with scheduled listening at the same mission duration and power budget. Charge for transmitting, receiving, and surface transfers. |
| 18 | **No measured trade-off between underwater messages and surfacing.** The simulation lacks surface exchanges, surface drift, and the time lost from sampling on ascent and at the surface. | Keep the survey time or energy budget fixed and compare acoustic updates with occasional bulk transfer on surfacing. Report underwater coverage and delay together. |

### Gliders, sensors and navigation

| Priority | Physical gap | Proposed test |
| ---: | --- | --- |
| 19 | **Depth and horizontal motion are separate curves.** In the reconnect experiment, the gliders run prescribed tracks while a triangular depth profile controls the link. Real buoyancy, trim, drag and reversal interact. | Use a simple through-water flight model, fit it to a measured or published dive, and check speed, glide ratio and dive/climb turnaround together. Keep the prescribed-track control. |
| 20 | **Gliders know position exactly in the reference replay.** The separate drift experiment knows through-water velocity exactly, ignores current in dead reckoning, and grants ideal fixes by the clock. | Take a surface fix only when the vehicle surfaces. Compare reset-only, a previous-dive current estimate, and revising old tags after a fix. Score estimated positions separately from sensor data quality. |
| 21 | **Position error can be shared across gliders.** Current error can push several estimates the same way, so the spread of estimates alone does not express uncertainty. | Vary the spatial correlation of current and heading errors. Report spread between gliders, error against a known simulation truth, and calibration of any stated confidence intervals. |
| 22 | **The reference sensor returns the exact local model value.** The detector only applies a threshold and the wire value is quantized; response lag, calibration and background noise are absent. | Choose a real tracer sensor or observable before setting noise and response constants. Check missed crossings and false detections on held-out samples, then separate physical sensor limits from bytes lost to quantization. |
| 23 | **The default packer sends no depth or location uncertainty.** The existing frame carries quantized east and north and a concentration code. Adding a field can reduce how many readings fit. | Compare depth-aware and depth-blind estimates with the same total bytes and airtime. Use a thin tracer layer where the missing depth matters. |
| 24 | **Closing the loop can change the experiment.** Reconnect paths never follow the estimate, while the reference tracker can use it at a dive boundary. | Run prescribed tracks first to isolate communications, then run the same conditions with steering enabled. Compare coverage, whether the fleet finds the plume again, and the cost of a bad position estimate. |

### Field references

- [Monterey Bay dye survey](https://doi.org/10.1175/JPO-D-12-0229.1): AUV transects through dye in stratified water; observed plume width as well as center.
- [Singapore acoustic-network trial](https://arl.nus.edu.sg/wp-content/publications/asilomar2014.pdf) and [UnetStack channel models](https://unetstack.net/handbook-ed1v3/unet-handbook_modems_and_channel_models.html): measured time dependence of link reception and field-derived models.
- [WHOI Micromodem](https://acomms.whoi.edu/micro-modem/) and [underwater sensor-network sea trials](https://www.mdpi.com/2077-1312/10/9/1268): packet timing and link variability in deployed systems.
- [Slocum flight model](https://doi.org/10.1175/JTECH-D-18-0168.1) and [Spray operations](https://doi.org/10.1175/JTECH-D-15-0252.1): measured flight behavior, surfacing and GPS navigation.
- [Spray depth-averaged current method](https://doi.org/10.1175/JTECH-D-17-0200.1): comparing between-fix displacement with estimated through-water motion; an underwater position remains an estimate.
- [Field comparison of Slocum sensor response](https://doi.org/10.1175/JTECH-D-10-05030.1): lag and calibration can matter when crossing a sharp gradient. Those salinity results do not set the response of a dye fluorometer.
