# Shoal in five minutes

Shoal simulates underwater gliders trying to locate a drifting chemical plume. A glider sends at most 32 bytes when it gets a turn on the acoustic link. **Watch online:** The first two examples use saved simulation results and open right here, with no setup. **Run your own:** Start Scenario Lab on your computer, then open it in a browser on that same computer. The public site does not run new simulations.

## 1. Can the fleet agree and still be wrong?

**Yes. Their estimates were within 42 m of each other and averaged 1.6 km from the true plume center.** That happened after three hours of dead reckoning from the launch fix. In the same run with perfect positions, the final mean error was 0.33 km.

The gliders sampled the same water. What changed was the location each glider wrote on its readings. They agreed on the wrong place because their position errors pointed in much the same direction.

[Read the navigation-drift study](navigation-drift.md#what-happened).

## 2. Does it matter when frames are lost?

**Yes. Scattered loss and a sustained blackout let through roughly the same share of eligible frames in the comparison, but only the blackout left the west group behind when contact returned.**

[Open the 3D replay at 40:00](../site/reconnect-viewer.html?t=2400). At the moment contact returns, compare **Waiting** in Fleet split with **Already there** in Scattered loss. On a phone, tap the two recording tabs to compare the same point on the clock. To see why, jump back to **Plume moves** and watch the west estimates. [Read the experiment notes](reconnect.md#first-result).

## 3. Run a batch with your own settings

Scenario Lab runs on your computer. From a current Shoal checkout, start it before sharing your screen:

```sh
cargo run --release --locked -p shoal-lab
```

[Open local Scenario Lab](http://127.0.0.1:8787/?preset=interview) **on the same computer.** The interview preset fills in a quick eight-run comparison. Change a loss rate or a packing rule, then press **Run**. The service runs your choices and lets you download the results as CSV or open a run in Rerun.

If you are just visiting the website, use the two recorded answers above. They do not need a running server.
