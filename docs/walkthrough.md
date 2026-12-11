# Shoal in five minutes

Twenty minutes into the run, a new plume appears to the east. The gliders on that side pick it up. For the next twenty minutes, the three to the west hear nothing from them. In the comparison run there's no blackout: some messages still go missing, but a few new readings make it west.

<a id="1-does-it-matter-when-frames-are-lost"></a>

## 1. Network Partition vs. Independent Loss

[Open the 3D replay at 40:00](../site/reconnect-viewer.html?t=2400). That's when the two groups can talk again. Compare the west gliders' estimates with the green plume marker. After the blackout, their median error is **3.92 km**. With scattered loss it's **0.11 km**.

In **Jump to**, choose **First new west readings**. At **40:30**, the east sends a frame with readings the west hasn't seen, the first such send after contact returns. In the simulation the frame finishes reaching the west at about **40:36**, so **40:40** is the first estimate that can use it. The replay marks the send slot; it doesn't show when the readings were taken. Step forward ten seconds using **Speed, step, share**. Starting at **40:40**, at least two west estimates are within 1.5 km of the plume center at each of the next three samples, including that one. The west group in the other run was already that close when contact returned.

[See what changes when a different glider transmits first](reconnect.md#does-forty-seconds-generalize). Both recordings are from the simulation.

<a id="2-can-the-fleet-agree-and-still-be-wrong"></a>

## 2. Dead-Reckoning Drift

In the next experiment, all the messages get through. After three hours, three gliders put the plume **within 42 m** of each other. On average, their estimates are **1.6 km from the true center**.

The gliders can't get a GPS fix underwater, and their estimates of their own positions drift in much the same direction. They share good measurements with bad coordinates. Give them their true positions on the same tracks and their final average error drops to **0.33 km**.

[Read the navigation-drift study](navigation-drift.md#what-happened).

<!-- NAVIGATION_DRIFT_ASSETS -->

<a id="3-run-a-batch-with-your-own-settings"></a>

## 3. Acoustic Frame Packing

The blackout replay is about when messages get through. [Acoustic Frame Packing](results.md) asks what belongs in those messages. You can read the results online. To try a different loss rate or sending rule yourself, start Scenario Lab from your Shoal checkout:

```sh
cargo run --release --locked -p shoal-lab
```

[Open Scenario Lab](http://127.0.0.1:8787/?preset=interview) on the same computer. The link fills in eight cases. Edit them if you like, then press **Run**. You can download the scores as CSV or open an individual run in Rerun.
