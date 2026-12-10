# Scenario

The comparison uses a twelve-hour run on a 10 km by 10 km patch of simulated ocean. Four gliders try to follow a chemical plume. The other eight survey along fixed headings and sample whatever they cross. Those roles are assigned before launch.

## A reference run

A circular current carries the plume, which spreads as it drifts. The simulation replaces it every four hours with a source at least 4 km away. Gliders sample concentration at their own position every 20 seconds. A tracker holds its heading for a three-hour dive. At the next dive it aims at the strongest sample it collected, or at its own estimate if it detected nothing.

Each glider combines its own readings with those it receives. To estimate the plume center, it averages detections near the strongest recent reading, giving more weight to stronger and newer readings. Detections older than three hours are ignored.

## How they talk

One glider broadcasts in each 10-second slot. With twelve gliders in a fixed rotation, each transmits once every two minutes. A frame holds the sender's status, up to four observations, and a checksum. Beyond 5 km a frame does not arrive. Within range the model can drop the frame or flip one bit in a frame that survives. The checksum lets a receiver discard a corrupted frame.

<p align="center">
  <img src="images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What the project compares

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
| Observation age | Weight falls to about 37% after 30 min; readings older than 3 h are ignored |

See [Research](research.md) for the source of the modem rate and the assumptions behind the other parameters.
