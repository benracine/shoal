# shoal

## What we are trying to do

This project asks how a fleet of underwater gliders can find a drifting chemical plume when they cannot use radio. Seawater blocks radio, so the vehicles share one underwater sound link that runs at about **[80 bits per second](https://acomms.whoi.edu/micro-modem/)** (WHOI Micro-Modem Rate 0). Only one glider may speak at a time, each turn carries only a short sentence, and up to half of the messages never arrive—sound in seawater is wrecked by noise, echoes, and distance ([why](docs/scenario.md#how-they-talk)).

The mix of jobs is fixed **before launch**—who surveys and who chases—but after that there is **no control room and no leader in the water**. Nobody assigns tasks live, and nobody holds the true map. Each glider builds its own idea of where the plume is from what its sensor just measured and from whatever snippets of peer data made it through. The question this project measures is:

> When it is finally my turn to speak, **what 32 bytes do I send** so the others still find the plume?

A **shoal** of fish moves as one with no leader; each fish reacts only to the neighbors it can sense. Once the gliders are submerged, this project asks the same of them, except that their jobs were handed out in the mission plan rather than elected on the fly.

<p align="center">
  <img src="docs/images/shoal-rerun.gif" alt="Rerun playback of twelve gliders tracking a drifting plume: ocean view, picture error, status age, and channel charts" width="720" />
</p>

## The result so far

Across 100 seeds and four frame-loss rates, **value per byte** keeps the fleet’s median picture error lowest. Round-robin is roughly twice as far from the truth; freshest-first is close but still behind. Regenerate with `just sweep` then `just chart`.

<p align="center">
  <img src="docs/images/strategy-sweep.svg" alt="Line chart of median picture error versus frame loss for value per byte, freshest-first, and round-robin" width="720" />
</p>

## Watch a run

Start with the hosted recording at [benracine.github.io/shoal](https://benracine.github.io/shoal/), or the [mission board](https://benracine.github.io/shoal/ops.html).

```sh
just sim    # run a 12 h scenario, write output/shoal.rrd
just view   # open it in the Rerun web viewer
just sweep  # write output/sweep.csv and .parquet
just chart  # refresh docs/images/strategy-sweep.svg
```

## Read more

- [Reference scenario](docs/scenario.md) — fleet mix, channel timing, why frames drop, and the three packing strategies.
- [Architecture](ARCHITECTURE.md) explains how the pieces fit and what is deferred.
- [Research notes](docs/research.md) list the field numbers behind the models (including the acoustic rate).
- [Decision records](docs/adr/) capture why merge-friendly shared state, why a custom simulator, and why value per byte.
- [Requirements](https://benracine.github.io/shoal/requirements/) state what the system must do, each tied to its tests ([source](https://github.com/benracine/shoal/tree/main/requirements)).
- [Contributing](CONTRIBUTING.md) covers setup, commands, and standards.
- [Roadmap](ROADMAP.md) lists what is done and what is next.
