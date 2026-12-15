# Shoal

**Across the ridge.** Three gliders are sampling a drifting tracer when shore asks them to sample twice as often. Only one can hear the surface gateway. The others get the command from their neighbors, and their reports take a different amount of time to make it back.

[Watch the Bevy replay](https://benracine.github.io/shoal/ridge.html) · [Read the experiment design](spec/SPEC-ridge-study.md) · [Inspect the Rust recorder](crates/shoal-sim/examples/ridge.rs)

In the ridge run, glider C applies the command at **4:53.524**. Shore first sees C's confirmation at **6:13.475**, in a report forwarded by glider A. In the matched flat-bottom run, C applies at **1:33.523**. The tracks and transmission slots are the same; seabed obstruction is the difference. This is a synthetic comparison, not a field result.

## Earlier experiments

| Experiment | What it asks |
| --- | --- |
| [Reference fleet and packing sweep](https://benracine.github.io/shoal/docs/results.html) | Which readings should twelve gliders pack into each 32-byte frame? |
| [Reconnect](https://benracine.github.io/shoal/docs/reconnect.html) | Does a sustained outage make the fleet fall further behind than scattered losses? |
| [Navigation drift](https://benracine.github.io/shoal/docs/navigation-drift.html#what-happened) | Can gliders agree when their observations carry the wrong coordinates? |
| [Plume history](https://benracine.github.io/shoal/docs/passive-plume.html) | What stays in the water after the source moves? |

## Run a quick check

From a clean checkout with Rust installed:

```sh
cargo test --locked -p shoal-sim --example ridge
cargo run --locked -p shoal-sim --example ridge -- ridge-study.json
```

The first command checks command adoption, delayed reports and the shared frame budget. The second writes both runs to the JSON recording that Bevy reads. The first run downloads and compiles dependencies. For a quick tour of recorded runs or a local scenario batch, see [Shoal in five minutes](https://benracine.github.io/shoal/docs/walkthrough.html). For build and verification commands, see [Contributing](CONTRIBUTING.md).
