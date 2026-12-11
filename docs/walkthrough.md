# Shoal in five minutes

Shoal simulates underwater gliders tracking a drifting chemical plume over an acoustic link. Each message can carry at most 32 bytes. The two studies below use saved simulation results and need no setup. To change the inputs and run new cases, use Scenario Lab on your own computer. The public site serves recordings; it does not run the simulator.

## 1. Can the fleet agree and still be wrong?

**Yes. Their estimates were within 42 m of each other and averaged 1.6 km from the true plume center.** That happened after three hours of dead reckoning from the launch fix. In the same run with perfect positions, the final mean error was 0.33 km.

The gliders sampled the same water. What changed was the location each glider wrote on its readings. They agreed on the wrong place because their position errors pointed in much the same direction.

[Read the navigation-drift study](navigation-drift.md#what-happened).

## 2. Does it matter when frames are lost?

**Yes. Scattered loss and a sustained blackout let through roughly the same share of eligible frames in the comparison, but only the blackout left the west group behind when contact returned.**

[Open the 3D replay at 40:00](../site/reconnect-viewer.html?t=2400). At the moment contact returns, compare the west gliders’ plume location error for the blackout and scattered loss. Both views use the same clock. Press Play to see the west group catch up, or choose **Plume moves** to see when the estimates first fall behind. [Read the experiment notes](reconnect.md#first-result).

## 3. Run a batch with your own settings

Skip this step if you only want to see the recorded studies. To run a batch, open a terminal in your Shoal checkout and start the local server:

```sh
cargo run --release --locked -p shoal-lab
```

Once the command is listening on port 8787, [Open local Scenario Lab](http://127.0.0.1:8787/?preset=interview) in a browser on **that same computer**. This link requires the local server; it will not open from another device. The preset fills in eight cases without running them. Change a loss rate or packing rule, then press **Run**. Download the results as CSV or open a selected run in Rerun.
