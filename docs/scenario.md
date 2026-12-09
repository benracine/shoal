# Scenario

What happens in a reference run, and what the ocean and channel force. Defaults match `just sim` (`Config::new` in `shoal-sim`). The seed sweep keeps these fixed and varies frame loss across 0%, 10%, 30%, and 50%. Field sources for the acoustic numbers live in [research notes](research.md).

## A reference run

Twelve gliders start on a 10 km by 10 km square of water. Four are **trackers**: they chase a drifting chemical plume. Eight are **surveyors**: they hold a survey heading and sample whatever they cross. The mix is configuration chosen before launch, not a boss reassigning jobs mid-run.

The ocean is a stage with two moving pieces. A steady Rankine-like **eddy** (circular current) peaks at 0.2 m/s about 3 km from its center, then falls off. A **plume** is a patchy Gaussian cloud: several offset blobs around a center that the eddy advects, while the cloud slowly spreads. Every four hours the sim replaces the plume with a new source at least 4 km from the old one, so stale detections do not keep pulling estimates into empty water.

Each glider moves at 0.3 m/s through the water, plus the local current. Headings bounce off the domain edges. A tracker may change heading only when a three-hour dive ends: it aims at its strongest recent sample, or at its own plume estimate if it never detected anything. A surveyor never chases; it keeps covering ground.

While they move, they sense concentration only where they are (every 20 s), fold in any peer frames they hear, and keep a local copy of the fleet picture. Old observations keep an honest age: weight falls with an e-fold near 30 minutes and is ignored after three hours. Each vehicle's plume estimate is a weighted centroid of detections near its strongest recent reading (within about 1.5 km). A replaced source's corpse therefore does not dominate. The run scores **picture error** (distance from that estimate to the true plume center), how stale each peer's last known position is, and how many frames arrived versus how many were lost. You can replay the whole story in [Rerun](https://rerun.io/).

## Defaults

| Parameter | Value |
| --- | --- |
| Fleet | 12 vehicles (4 trackers, 8 surveyors) |
| Run length | 12 h |
| Domain | 10 km × 10 km |
| Glider speed | 0.3 m/s through water |
| Tracker dive | 3 h between heading changes |
| Acoustic link | [80 bps](https://acomms.whoi.edu/micro-modem/), half-duplex (WHOI Rate 0) |
| Frame | 32 bytes, up to 4 observations + status + CRC-16 |
| Turn taking | 10 s slots, round-robin (~2 min between sends) |
| Acoustic range | 5 km |
| Frame loss | set per run (0-50%); 2% bit corruption when in range |
| Sound speed | 1.5 km/s (~0.67 s/km) |
| Sensing step | every 20 s |
| Position grid | ~39 m cells (256 × 256 over the domain) |
| Eddy | peak 0.2 m/s at 3 km radius, Rankine-like |
| Plume | patchy Gaussian; replaced every 4 h, ≥ 4 km from the old source |
| Observation weight | e-fold ~30 min; ignored after 3 h |
| Strategies compared | round-robin, freshest-first, value per byte |

## How they talk

The fleet shares one channel, and only one glider may transmit at a time (half-duplex, with numbers in the [WHOI Rate-0](https://acomms.whoi.edu/micro-modem/) style). Turns last about ten seconds and rotate in a fixed order. With twelve vehicles each glider waits about **two minutes** between sends. Each turn carries **32 bytes** (about one short sentence) with the sender's position and a few coarse plume readings. Fleet size and slot order are part of the same mission plan that assigned the jobs, so each vehicle is configured with N and its place in the rotation before launch.

Many messages fail. Sound in seawater is a bad wire: noise, surface and bottom echoes (multipath), range fading, and motion while a multi-second packet is still in the water. Field reports lose **20-50%** of frames, and copies or late arrivals are normal. The project sweeps up to 50% loss because bad days are real, not because every day is that bad. Each glider folds what it hears into its own picture rather than voting on a single shared truth. Arrival order does not matter. **Choosing what to put in those 32 bytes** does.

<p align="center">
  <img src="images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What the project compares

The project compares three ways to fill the same 32-byte budget. **Round-robin** sends the next unsent item in a fixed order. **Freshest-first** sends the newest readings. **Value per byte** sends what most helps a peer's plume guess per byte, given what the sender thinks that peer already has. It also boosts an observation when its origin is still sensing the plume.

<p align="center">
  <img src="images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Scope

The channel is the hard part, and it uses field-reported numbers. The 100-seed strategy chart and a thin [strategy board](https://benracine.github.io/shoal/ops.html) are live. A fuller React console and current-aware steering into dive headings are still deferred ([roadmap](roadmap.md)).
