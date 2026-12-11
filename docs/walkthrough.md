# Shoal in five minutes

At 20:00 the plume moves east. The east gliders pick up new readings, but a blackout keeps them from telling the west group. In the other recording, messages drop one by one and a few of the new readings get through.

## 1. Does it matter when frames are lost?

[Open the 3D replay at 40:00](../site/reconnect-viewer.html?t=2400). Contact has just returned. The west group is **3.91 km off** in the blackout recording and **0.22 km off** under scattered loss, measured as the median plume location error in each recording.

Use **Jump to → First new west readings** to stop at 40:30, the first recorded send slot after reconnect in which new readings from the east reach the west. Under **Speed, step, share**, advance one ten-second sample. The blackout run now begins meeting the recovery rule. The scattered-loss run had already met it.

[Read why the wait depends on who gets to speak](reconnect.md#first-result). Both recordings are from the same simulated setup; they are not measurements from the ocean.

## 2. Can the fleet agree and still be wrong?

**Yes. Their estimates were within 42 m of each other and averaged 1.6 km from the true plume center.** That happened after three hours of dead reckoning from the launch fix. In the same run with perfect positions, the final mean error was 0.33 km.

This time, messages got through. The gliders sampled the same water. What changed was the location each glider wrote on its readings. They agreed on the wrong place because their position errors pointed in much the same direction.

[Read the navigation-drift study](navigation-drift.md#what-happened).

<!-- NAVIGATION_DRIFT_ASSETS -->

## 3. Run a batch with your own settings

The recordings above need no setup. The public site does not run new simulations. To run a batch, open a terminal in your Shoal checkout and start the local server:

```sh
cargo run --release --locked -p shoal-lab
```

Once the command is listening on port 8787, [Open local Scenario Lab](http://127.0.0.1:8787/?preset=interview) in a browser on **that same computer**. This link requires the local server; it will not open from another device. The preset fills in eight cases without running them. Change a loss rate or packing rule, then press **Run**. Download the results as CSV or open a selected run in Rerun.
