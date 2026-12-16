# Shoal

**Before the ship arrives.** One of three gliders hears a right whale call, but its underwater messages can't reach shore directly. Shore asks for the call records first. Can the other gliders forward enough evidence before a ship enters the watch area?

[Read the study](docs/whale-watch.md) · [Inspect the experiment design](spec/SPEC-whale-watch.md) · [Read the Rust recorder](crates/shoal-sim/examples/whale_watch.rs)

In the modeled ridge case, relays get enough evidence to shore at **37:50**. Direct reporting has to wait until the glider surfaces at **58:00**. The ship enters at **42:00**. The two policies tie when the direct link is clear and when neither can find an underwater route. These are simulated delivery times, not field measurements or a system for issuing ship advisories.

## Earlier experiments

| Experiment | What it asks |
| --- | --- |
| [Across the ridge](https://benracine.github.io/shoal/ridge.html) | How long does it take shore to learn a glider has acted on an order? |
| [Reference fleet and packing sweep](https://benracine.github.io/shoal/docs/results.html) | Which readings should twelve gliders pack into each 32-byte frame? |
| [Reconnect](https://benracine.github.io/shoal/docs/reconnect.html) | Does a sustained outage make the fleet fall further behind than scattered losses? |
| [Navigation drift](https://benracine.github.io/shoal/docs/navigation-drift.html#what-happened) | Can gliders agree when their observations carry the wrong coordinates? |
| [Plume history](https://benracine.github.io/shoal/docs/passive-plume.html) | What stays in the water after the source moves? |

## Reproduce the whale watch

```sh
mkdir -p output/whale
cargo test --locked -p shoal-sim --example whale_watch
cargo run --locked -p shoal-sim --example whale_watch -- output/whale/whale-recording.json output/whale/whale-watch.rrd
python3 scripts/check_whale_recording.py output/whale/whale-recording.json
```

The browser replay reads the JSON. Rerun opens the RRD from the same invocation. See [the replay build notes](site/bevy/README.md) and [Contributing](CONTRIBUTING.md) for verification and site commands.
