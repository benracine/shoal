# shoal

A **shoal** of fish moves as one with no leader; each fish reacts only to the neighbors it can sense. This project asks the same of underwater gliders that can barely talk.

From one glider's seat: every couple of minutes I get one 32-byte sentence on a shared underwater channel that drops up to half my frames—what do I say so the others still find the plume?

<p align="center">
  <img src="docs/images/shoal-hero.jpg" alt="Twelve underwater gliders around a drifting plume; only one is transmitting sound rings on the shared acoustic channel" width="720" />
</p>

Twelve gliders track a drifting plume with no central picture. Seawater blocks radio, so they share one half-duplex acoustic channel at ~80 bps (WHOI Rate‑0 style): one speaker at a time, ~10 s turns, a short sentence every couple of minutes. This deterministic Rust simulation compares strategies for filling each frame and measures how far each vehicle's picture strays from the truth. Every message, drop, and stale belief replays in [Rerun](https://rerun.io/).

> **Status:** early. The plume sim, channel, strategies, and hosted recording work today; the seed-sweep chart is next. See the [roadmap](ROADMAP.md).

## Watch a run

Hosted: [benracine.github.io/shoal](https://benracine.github.io/shoal/) embeds Rerun 0.45 next to the curated recording.

```sh
just sim    # run a 12 h scenario, write output/shoal.rrd
just view   # open it in the Rerun web viewer
```

## Why it is hard

- **Sound, not radio:** seawater blocks RF, so the fleet shares one acoustic modem channel and must take turns.
- **The channel is tiny:** ~80 bps and 32-byte frames mean each turn carries about a sentence; twelve vehicles stretch that to minutes between sends.
- **The channel is lossy:** field reports lose 20–50% of frames to noise, multipath, and range.
- **Nobody has the whole picture:** each vehicle estimates the plume from its own observations plus whatever reached it, and that picture ages.

<p align="center">
  <img src="docs/images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What it compares

- **Round-robin:** send the next unsent item in a fixed order.
- **Freshest-first:** send the newest observations.
- **Value per byte:** send what most reduces the receiver's picture error per byte, given what the sender believes the receiver already has.

Shared state merges as CRDTs, so delivery order and duplicates do not matter; the interesting part is choosing what to send.

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Scope

The ocean is a stage: one steady eddy and a patchy plume that is replaced every four hours. The channel is the hard part and is modeled with field-reported numbers. Satellite links, a shore service, and an operator console are out of scope.

## Read more

- [Architecture](ARCHITECTURE.md): how the pieces fit, and what is out of scope
- [Decision records](docs/adr/): why CRDTs, why a custom simulator, why value per byte
- [Requirements](https://benracine.github.io/shoal/requirements/): StrictDoc HTML of what the system must do, each traced to its tests ([source](requirements/))
- [Contributing](CONTRIBUTING.md): setup, commands, standards
- [Roadmap](ROADMAP.md): what is done and what is next
