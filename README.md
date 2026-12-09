# shoal

## What we are trying to do

This project asks how a fleet of underwater gliders can find a drifting chemical plume when they cannot use radio. Seawater blocks radio, so the vehicles share one underwater sound link that runs at about **[80 bits per second](https://acomms.whoi.edu/micro-modem/)** (WHOI Micro-Modem Rate 0). Only one glider may speak at a time, each turn carries only a short sentence, and up to half of the messages never arrive.

The mix of jobs is fixed **before launch**—who surveys and who chases—but after that there is **no control room and no leader in the water**. Nobody assigns tasks live, and nobody holds the true map. Each glider builds its own idea of where the plume is from what its sensor just measured and from whatever snippets of peer data made it through. The question this project measures is:

> When it is finally my turn to speak, **what 32 bytes do I send** so the others still find the plume?

A **shoal** of fish moves as one with no leader; each fish reacts only to the neighbors it can sense. Once the gliders are submerged, this project asks the same of them, except that their jobs were handed out in the mission plan rather than elected on the fly.

## Reference scenario

Defaults for `just sim` (`Config::new` in `shoal-sim`). The seed sweep keeps these fixed and varies frame loss across 0%, 10%, 30%, and 50%. Field sources for the acoustic row live in [research notes](docs/research.md).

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

<p align="center">
  <img src="docs/images/shoal-preview.svg" alt="Animated preview of twelve gliders and a drifting plume from an early value-per-byte run" width="720" />
</p>

## Two kinds of glider

The mission plan picks the mix up front. The reference run uses **twelve** vehicles: four trackers and eight surveyors. That choice is configuration, not a boss in the loop.

A **tracker** chases the plume. It keeps one heading for a three-hour dive, and at the end of the dive it steers toward its strongest reading, or toward its own guess of the plume if it never detected anything. A **surveyor** keeps a survey heading and samples whatever water it crosses. It does not chase; it keeps covering ground and sharing what it finds.

After launch, both kinds sense only where they are, keep a local copy of the fleet picture, and take turns on the same channel. No one reassigns roles mid-run. How a glider knows there are eleven others is not discovered at sea: the fleet size and the slot order are part of the same mission plan that assigned the jobs, so each vehicle is configured with N and its place in the rotation before launch.

## How they talk

The fleet shares one channel, and only one glider may transmit at a time (half-duplex, with numbers in the [WHOI Rate‑0](https://acomms.whoi.edu/micro-modem/) style). Turns last about ten seconds and rotate in a fixed order, so with twelve vehicles each glider waits about **two minutes** between sends. Each turn carries **32 bytes**—about one short sentence—with the sender’s position and a few coarse plume readings.

Many messages fail. Field reports lose **20–50%** of frames to noise, echoes, and distance, and copies or late arrivals are normal. Each glider folds what it hears into its own picture rather than voting on a single shared truth. Arrival order does not matter; **choosing what to put in those 32 bytes** does.

<p align="center">
  <img src="docs/images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What each glider must do

On every time step, each vehicle flies its current heading—trackers only pick a new heading when a dive ends—samples the water where it is, and remembers that reading. It folds in any messages it heard, then guesses where the plume is from that picture, leaving old data marked as old. When its turn comes, it fills up to 32 bytes by a sending rule and transmits, unless the channel drops the message.

The run scores how far each guess sits from the true plume center (**picture error**), how stale each peer’s last known position is, and how many frames arrived versus how many were lost. You can replay the whole story in [Rerun](https://rerun.io/).

## The result so far

Across ten seeds and four frame-loss rates, **value per byte** keeps the fleet’s median picture error lowest. Round-robin is roughly twice as far from the truth; freshest-first is close but still behind. Regenerate with `just sweep` then `just chart`.

<p align="center">
  <img src="docs/images/strategy-sweep.svg" alt="Line chart of median picture error versus frame loss for value per byte, freshest-first, and round-robin" width="720" />
</p>

## Watch a run

Start with the hosted recording at [benracine.github.io/shoal](https://benracine.github.io/shoal/), or the [mission board](https://benracine.github.io/shoal/ops.html). The docs and requirements hang off that site.

```sh
just sim    # run a 12 h scenario, write output/shoal.rrd
just view   # open it in the Rerun web viewer
just sweep  # write output/sweep.csv and .parquet
just chart  # refresh docs/images/strategy-sweep.svg
```

## What the project compares

The project compares three ways to fill the same 32-byte budget. **Round-robin** sends the next unsent item in a fixed order. **Freshest-first** sends the newest readings. **Value per byte** sends what most helps a peer’s plume guess per byte, given what the sender thinks that peer already has.

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Scope

The ocean is a stage: one steady eddy and a patchy plume that is replaced every four hours. The channel is the hard part, and it uses field-reported numbers. A thin [mission board](https://benracine.github.io/shoal/ops.html) is live; a fuller React console and current-aware steering are deferred until the seed-sweep chart ships.

## Read more

- [Architecture](ARCHITECTURE.md) explains how the pieces fit and what is deferred.
- [Research notes](docs/research.md) list the field numbers behind the models (including the acoustic rate).
- [Decision records](docs/adr/) capture why merge-friendly shared state, why a custom simulator, and why value per byte.
- [Requirements](https://benracine.github.io/shoal/requirements/) state what the system must do, each tied to its tests ([source](https://github.com/benracine/shoal/tree/main/requirements)).
- [Contributing](CONTRIBUTING.md) covers setup, commands, and standards.
- [Roadmap](ROADMAP.md) lists what is done and what is next.
