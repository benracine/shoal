# Shoal

**Similar packet loss. Very different outcomes.** In Shoal’s reconnect experiment, six underwater gliders share readings in 32-byte acoustic frames. At the same point in two recorded runs, the west gliders’ median plume location error was **3.92 km** after a sustained blackout and **0.11 km** under scattered loss. These are simulation results, not field measurements.

**[Open the replay at 40:00](https://benracine.github.io/shoal/reconnect-viewer.html?t=2400)** · [Read the 12-seed comparison](https://benracine.github.io/shoal/docs/reconnect.html#first-result) · [Read the frame codec](crates/shoal-protocol/src/codec.rs#L1-L131) · [See the 32-byte test](crates/shoal-protocol/src/codec.rs#L177-L190)

Ben Racine built Shoal as a deterministic Rust simulation of a fleet trying to locate a drifting chemical plume. The modem's [80-bit-per-second rate](https://acomms.whoi.edu/micro-modem/) grounds the bandwidth constraint; the ocean, gliders, and packet delivery are modeled.

## The experiments

| Experiment | What it asks |
| --- | --- |
| [Reference fleet and packing sweep](https://benracine.github.io/shoal/docs/results.html) | With twelve gliders, which observations should go into each frame? |
| [Reconnect](https://benracine.github.io/shoal/docs/reconnect.html) | With six gliders, does losing messages all at once change when the west group catches up? |
| [Navigation drift](https://benracine.github.io/shoal/docs/navigation-drift.html#what-happened) | With three gliders, can their estimates agree when the readings carry the wrong coordinates? |
| [Plume history](https://benracine.github.io/shoal/docs/passive-plume.html) | What stays in the water after the source moves? |

## Run a quick check

From a clean checkout with Rust installed:

```sh
cargo test --locked -p shoal-protocol a_full_frame_fits_the_modem
```

Expect one passing test that fills a frame and verifies it fits in 32 bytes. The first run downloads and compiles dependencies. For a quick tour of recorded runs or a local scenario batch, see [Shoal in five minutes](https://benracine.github.io/shoal/docs/walkthrough.html). For build and verification commands, see [Contributing](CONTRIBUTING.md).
