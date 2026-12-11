# Scenario

The reference fleet spends twelve hours in a 10 km by 10 km patch of simulated ocean. All twelve gliders sample the water they cross every 20 seconds. Each builds a plume estimate from its own detections and readings from the other gliders. They differ in what they do with that estimate.

- **Eight surveyors** hold their heading and turn back at the domain boundary. Neither their own detections nor their plume estimate changes where they steer.
- **Four trackers** can choose a new heading at the end of each three-hour dive. They aim back toward the strongest detection they measured on that dive if it is more than 50 m away. Otherwise they aim for their own plume estimate if it is more than 300 m away, or keep their heading. The estimate can include readings from the surveyors.

Surveyors always report **Surveying**. A tracker reports **Tracking** if its latest sample met the detection cutoff. If it did not, it reports **Converging** when its estimate is more than 300 m away, and **Searching** otherwise. These are sensing states; the tracker does not change its heading on every sample.

[Acoustic Frame Packing](results.md) keeps those roles fixed and varies which readings they send. The replay with a communication blackout uses prescribed tracks instead.

## A reference run

The sensor reads a unitless number between 0 and 1 at the glider’s position. One is the model peak. These values are not concentrations in physical units. The separate [tracer study](passive-plume.md) reports the amount of tracer per horizontal area in mg/m².

A circular current carries the plume, which spreads as it drifts. Every four hours the simulation clears the plume and starts a new one at least 4 km away.

Each glider puts its own readings and the ones it receives on the same map. To estimate the plume center, the [node](../crates/shoal-protocol/src/node.rs) starts with the detection that has the greatest concentration after weighting for age. It averages the detections within 1.5 km of that point with the same weights and skips weights at or below 0.000001. The estimate does not drop a reading at a fixed age. Three hours is the age limit for choosing observations to transmit under the value-per-byte rule.

## Coordinates

The map uses local meters. The southwest corner is `(0, 0)`, `x` increases east, and `y` increases north. For the default 10 km square, `(5000, 5000)` is the center. It is not a latitude or longitude. Rust's [`Vec2`](../crates/shoal-environment/src/lib.rs) represents those two horizontal axes.

Depth, where modeled, is separate: 0 m is the surface and larger numbers mean farther down. The reference simulation samples a horizontal field; the reconnect viewer shows glider depth, but its plume concentration is still independent of depth. The 3D viewers draw depth downward at four times the horizontal scale so the dive is visible.

A frame sends the cell index for each horizontal coordinate, not the meter value. There are 256 cells along each axis, about 39 m per cell in the default domain. The receiver converts an index to the middle of that cell. Depth is not in the frame.

## How they talk

One glider broadcasts every ten seconds. The other eleven can receive on that turn. It takes two minutes for the rotation to come back around to the same sender. A frame holds the sender's status, up to four observations, and a checksum. Beyond 5 km a frame does not arrive. Within range the model can drop the frame or flip one bit in a frame that survives. The checksum lets a receiver discard a corrupted frame.

<p align="center">
  <img src="images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

<a id="what-the-project-compares"></a>

## Choosing which readings to send

The three rules fill the same 32-byte frame:

- **Round-robin** selects the next observations in a fixed rotation.
- **Freshest-first** selects the newest available observations.
- **Value per byte** ranks observations by estimated usefulness to peers given what they are thought to have, divided by the bytes needed to send them. It gives extra weight to readings from vehicles still detecting the plume.

<p align="center">
  <img src="images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

The sweep runs each rule with seeds 1 through 100 at 0%, 10%, 30%, and 50% configured frame loss, for 1,200 runs. Even at 0% configured loss, range and corruption still apply. For each run, the simulator measures the distance between each glider's estimated plume center and the true center at each recorded tick. The chart takes the median of those distances for each run, then reports the median across seeds for each combination.

## Defaults

| Parameter | Value |
| --- | --- |
| Fleet | 12 vehicles (4 trackers, 8 surveyors) |
| Run length and domain | 12 h; 10 km × 10 km |
| Through-water speed | 0.3 m/s, plus the local current |
| Tracker dive | 3 h between heading changes |
| Link and slot | 80 bits/s; one sender per 10 s slot |
| Acoustic range and sound speed | 5 km; 1.5 km/s |
| Corruption | 2% chance of a one-bit flip after a frame survives range and loss |
| Position resolution | About 39 m (256 × 256 cells) |
| Current | Circular; peaks at 0.2 m/s at a radius of 3 km |
| Plume | Patchy Gaussian; replaced every 4 h, at least 4 km away |
| Observation age | Weight falls to about 37% after 30 min; 3 h cutoff applies only to value-per-byte send candidates |

See [Research](research.md) for the source of the modem rate and the assumptions behind the other parameters.
