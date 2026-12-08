# shoal

## What we are trying to do

Find a drifting chemical plume with underwater gliders that **cannot use
radio**. Seawater blocks it. The whole fleet shares one underwater sound
link at about **80 bits per second**—one speaker at a time, a short sentence
every couple of minutes, and up to half the messages never arrive.

Jobs are fixed **before launch** (who surveys, who chases). After that there
is **no control room and no leader in the water**: nobody assigns tasks live,
and nobody holds the true map. Each glider builds its own idea of where the
plume is from (1) what its sensor just measured and (2) whatever snippets from
the others made it through. The question this project measures is:

> When it is finally my turn to speak, **what 32 bytes do I send** so the
> others still find the plume?

A **shoal** of fish moves as one with no leader; each fish reacts only to the
neighbors it can sense. Once the gliders are submerged, this project asks the
same—except their “jobs” were handed out in the mission plan, not elected on
the fly.

<p align="center">
  <img src="docs/images/shoal-hero.svg" alt="Twelve underwater gliders on varied headings around a drifting plume; only one is transmitting sound rings on the shared acoustic channel" width="720" />
</p>

## Two kinds of glider (same body, different job)

The mission plan picks the mix up front. The reference run has **twelve**
vehicles—four chase, eight survey. That is configuration, not a boss in the
loop:

| Job | How many | What it does |
| --- | --- | --- |
| **Tracker** | 4 | Chases the plume. Keeps one heading for a three-hour dive; at the end of the dive it steers toward its strongest reading, or toward its own guess of the plume if it never detected anything. |
| **surveyor** | 8 | Keeps a survey heading and samples whatever water it crosses. It does not chase; it keeps covering ground and sharing what it finds. |

After launch, both kinds sense only where they are, keep a local copy of the
fleet picture, and take turns on the same channel—with no one reassigning
roles mid-run.

## How they talk

- **One shared channel, one speaker at a time** (half-duplex; WHOI Rate‑0
  style numbers).
- **About 10 seconds per turn**, in a fixed rotation. With twelve vehicles,
  each waits about **two minutes** between turns.
- **32 bytes per turn** (about one short sentence): where I am, plus a few
  coarse plume readings.
- **Many messages fail:** field reports lose **20–50%** of frames to noise,
  echoes, and distance. Copies and late arrivals are normal.
- **Merge, don’t vote:** each glider folds what it hears into its own
  picture. Arrival order does not matter; **choosing what to put in those
  32 bytes** does.

<p align="center">
  <img src="docs/images/turn-taking.svg" alt="Timeline of twelve 10-second slots on one shared channel; each vehicle waits about two minutes between turns" width="720" />
</p>

## What each glider must do

On every time step, each vehicle:

1. **Flies** its current heading (trackers only pick a new heading when a
   dive ends).
2. **Samples** the water where it is and remembers that reading.
3. **Folds in** any messages it heard.
4. **Guesses** where the plume is from that picture (old data stays marked
   old).
5. When its **turn** comes, **fills up to 32 bytes** by a sending rule and
   transmits—or the channel drops the message.

The run scores how far each guess sits from the true plume center
(**picture error**), how stale each peer’s last known position is, and how
many frames arrived vs were lost. You can replay the whole story in
[Rerun](https://rerun.io/).

## Watch a run

**Start here:** [benracine.github.io/shoal](https://benracine.github.io/shoal/)
— the hosted recording. Docs and requirements hang off that site.

```sh
just sim    # run a 12 h scenario, write output/shoal.rrd
just view   # open it in the Rerun web viewer
```

> **Status:** early. The plume sim, channel, sending rules, and hosted
> recording work today; the seed-sweep chart is next. See the
> [roadmap](ROADMAP.md).

## What the project compares

Three ways to fill the same 32-byte budget:

- **Round-robin:** send the next unsent item in a fixed order.
- **Freshest-first:** send the newest readings.
- **Value per byte:** send what most helps a peer’s plume guess per byte,
  given what the sender thinks that peer already has.

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Scope

The ocean is a stage: one steady eddy and a patchy plume that is replaced
every four hours. The channel is the hard part and uses field-reported
numbers. Satellite links, a shore service, and an operator console are out
of scope.

## Read more

- [Architecture](ARCHITECTURE.md): how the pieces fit, and what is out of scope
- [Decision records](docs/adr/): why merge-friendly shared state, why a custom simulator, why value per byte
- [Requirements](https://benracine.github.io/shoal/requirements/): what the system must do, each tied to its tests ([source](https://github.com/benracine/shoal/tree/main/requirements))
- [Contributing](CONTRIBUTING.md): setup, commands, standards
- [Roadmap](ROADMAP.md): what is done and what is next
