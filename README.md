# shoal

A shoal of fish moves as one with no leader; each fish reacts only to the neighbors it can sense. **shoal** asks that of ocean robots that can barely talk. They share no central picture, and their channel carries only a sentence every few minutes—so what should each one say?

Twelve underwater gliders track a drifting plume. They share one acoustic channel at 80 bps: each vehicle gets a 32-byte frame every couple of minutes, and up to half the frames are lost. This deterministic Rust simulation compares strategies for choosing what goes in each frame, and measures how far each vehicle's picture of the plume strays from the truth. Every message, drop, and stale belief replays in [Rerun](https://rerun.io/).

> **Status:** early. The plume sim, channel, strategies, and hosted recording work today; the seed-sweep chart is next. See the [roadmap](ROADMAP.md).

## Watch a run

Hosted: [benracine.github.io/shoal](https://benracine.github.io/shoal/) embeds Rerun 0.45 next to the curated recording.

```sh
just sim    # run a 12 h scenario, write output/shoal.rrd
just view   # open it in the Rerun web viewer
```

## Why it is hard

- **The channel is tiny:** 32-byte frames at 80 bps, one shared half-duplex channel, so vehicles take turns.
- **The channel is lossy:** 20 % to 50 % of acoustic frames are lost in field reports.
- **Nobody has the whole picture:** each vehicle estimates the plume from its own observations plus whatever reached it, and that picture ages.

## What it compares

- **Round-robin:** send the next unsent item in a fixed order.
- **Freshest-first:** send the newest observations.
- **Value per byte:** send what most reduces the receiver's picture error per byte, given what the sender believes the receiver already has.

Shared state merges as CRDTs, so delivery order and duplicates do not matter; the interesting part is choosing what to send.

## Scope

The ocean is a stage: one steady eddy and a patchy plume that is replaced every four hours. The channel is the hard part and is modeled with field-reported numbers. Satellite links, a shore service, and an operator console are out of scope.

## Agent skills

Procedural skills for coding agents live in [`skills/`](skills/) and are
listed on [skills.sh](https://skills.sh) after install:

```sh
npx skills add benracine/shoal
```

- `rust-swarm-engineering` — lint-clean Rust, determinism, Rerun conventions
- `writing-incose-requirements` — StrictDoc / INCOSE requirement writing
- `numerical-optimization` — estimation, scheduling, tolerances, sweeps

## Read more

- [Architecture](ARCHITECTURE.md): how the pieces fit, and what is out of scope
- [Decision records](docs/adr/): why CRDTs, why a custom simulator, why value per byte
- [Requirements](https://benracine.github.io/shoal/requirements/): StrictDoc HTML of what the system must do, each traced to its tests ([source](requirements/))
- [Contributing](CONTRIBUTING.md): setup, commands, standards
- [Roadmap](ROADMAP.md): what is done and what is next
