# Shoal

**Before the ship arrives.** One of three gliders hears a right whale call, but its underwater messages can't reach shore directly. Shore asks for the call records first. Can the other gliders forward enough evidence before a ship enters the watch area?

[Read the study](docs/whale-watch.md) · [Inspect the experiment design](requirements/whale-watch-design.sdoc) · [Read the Rust recorder](crates/shoal-sim/examples/whale_watch.rs)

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
just whale       # run the tests, print all six results and regenerate the replay files
just whale-view  # do the same, then open the RRD in native Rerun
```

Without Just, run `bash scripts/local_whale_replay.sh` (add `--view` to open the recording). You'll need the pinned Rust toolchain and Python 3. The viewing command also needs [native Rerun 0.45.0](https://github.com/rerun-io/rerun/releases/tag/0.45.0) on your PATH.

Look in `output/whale/` for the browser's event ledger (`whale-recording.json`), the native replay (`whale-watch.rrd`), and the independent audit (`whale-evidence.json`). The command fails if any of the six result times or the deadline differs from the reviewed baseline. To compare against an exact Pages release, see [Verify the published result](docs/whale-watch-verification.md#verify-the-published-result). Once dependencies are installed, it does not need a cloud service. See [Contributing](CONTRIBUTING.md) for site build commands.
