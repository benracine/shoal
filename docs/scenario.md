# Reference scenario

Defaults for `just sim` (`Config::new` in `shoal-sim`). The seed sweep keeps these fixed and varies frame loss across 0%, 10%, 30%, and 50%. Field sources for the acoustic numbers live in [research notes](research.md).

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
| Frame loss | set per run (0–50%); 2% bit corruption when in range |
| Sound speed | 1.5 km/s (~0.67 s/km) |
| Sensing step | every 20 s |
| Position grid | ~39 m cells (256 × 256 over the domain) |
| Eddy | peak 0.2 m/s at 3 km radius, Rankine-like |
| Plume | patchy Gaussian; replaced every 4 h, ≥ 4 km from the old source |
| Observation weight | e-fold ~30 min; ignored after 3 h |
| Strategies compared | round-robin, freshest-first, value per byte |

## Two kinds of glider

The mission plan picks the mix up front. The reference run uses **twelve** vehicles: four trackers and eight surveyors. That choice is configuration, not a boss in the loop.

A **tracker** chases the plume. It keeps one heading for a three-hour dive, and at the end of the dive it steers toward its strongest reading, or toward its own guess of the plume if it never detected anything. A **surveyor** keeps a survey heading and samples whatever water it crosses. It does not chase; it keeps covering ground and sharing what it finds.

After launch, both kinds sense only where they are, keep a local copy of the fleet picture, and take turns on the same channel. No one reassigns roles mid-run. How a glider knows there are eleven others is not discovered at sea: the fleet size and the slot order are part of the same mission plan that assigned the jobs, so each vehicle is configured with N and its place in the rotation before launch.

## How they talk

The fleet shares one channel, and only one glider may transmit at a time (half-duplex, with numbers in the [WHOI Rate‑0](https://acomms.whoi.edu/micro-modem/) style). Turns last about ten seconds and rotate in a fixed order, so with twelve vehicles each glider waits about **two minutes** between sends. Each turn carries **32 bytes**—about one short sentence—with the sender’s position and a few coarse plume readings.

Many messages fail. Sound in seawater is a bad wire: noise, surface and bottom echoes (multipath), range fading, and motion while a multi-second packet is still in the water. Field reports lose **20–50%** of frames, and copies or late arrivals are normal. The project sweeps up to 50% loss because bad days are real, not because every day is that bad. Each glider folds what it hears into its own picture rather than voting on a single shared truth. Arrival order does not matter; **choosing what to put in those 32 bytes** does.

<p align="center">
  <img src="images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What each glider must do

On every time step, each vehicle flies its current heading—trackers only pick a new heading when a dive ends—samples the water where it is, and remembers that reading. It folds in any messages it heard, then guesses where the plume is from that picture, leaving old data marked as old. When its turn comes, it fills up to 32 bytes by a sending rule and transmits, unless the channel drops the message.

The run scores how far each guess sits from the true plume center (**picture error**), how stale each peer’s last known position is, and how many frames arrived versus how many were lost. You can replay the whole story in [Rerun](https://rerun.io/).

## What the project compares

The project compares three ways to fill the same 32-byte budget. **Round-robin** sends the next unsent item in a fixed order. **Freshest-first** sends the newest readings. **Value per byte** sends what most helps a peer’s plume guess per byte, given what the sender thinks that peer already has.

<p align="center">
  <img src="images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Scope

The ocean is a stage: one steady eddy and a patchy plume that is replaced every four hours. The channel is the hard part, and it uses field-reported numbers. The 100-seed strategy chart and a thin [mission board](https://benracine.github.io/shoal/ops.html) are live; a fuller React console and current-aware steering into dive headings are still deferred ([roadmap](roadmap.md)).
