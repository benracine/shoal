# shoal

Twelve underwater gliders. One shared sound link at **[80 bits per second](https://acomms.whoi.edu/micro-modem/)**. Up to half the messages never arrive. No control room once they dive.

The question:

> When it is finally my turn to speak, **what 32 bytes do I send** so the others still find the plume?

<p align="center">
  <img src="docs/images/shoal-rerun.gif" alt="Rerun playback of twelve gliders tracking a drifting plume: ocean view, picture error, status age, and channel charts" width="720" />
</p>

Seawater blocks radio, so the fleet takes turns on one acoustic channel (WHOI Rate‑0 style). Jobs are fixed before launch—who surveys, who chases—then each vehicle builds its own picture from what it senses and what scraps of peer data make it through. Sound fails from noise, echoes, and distance ([why](docs/scenario.md#how-they-talk)). A **shoal** of fish moves with no leader; this project asks the same of the gliders after they submerge.

## The result so far

Across 100 seeds and four frame-loss rates, **value per byte** keeps the fleet’s median picture error lowest. Round-robin is roughly twice as far from the truth; freshest-first is close but still behind.

<p align="center">
  <img src="docs/images/strategy-sweep.svg" alt="Line chart of median picture error versus frame loss for value per byte, freshest-first, and round-robin" width="720" />
</p>

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Try it

Live recording and mission board: [benracine.github.io/shoal](https://benracine.github.io/shoal/).

```sh
just sim    # 12 h scenario → output/shoal.rrd
just view   # open in the Rerun web viewer
just sweep  # CSV + Parquet across seeds and loss rates
just chart  # refresh the README chart
```

## Read more

Depth lives in docs so this page stays the pitch. Start with the [reference scenario](docs/scenario.md) (fleet mix, channel, strategies), then [architecture](docs/architecture.md), [research notes](docs/research.md), [decision records](docs/adr/), [requirements](https://benracine.github.io/shoal/requirements/), [contributing](CONTRIBUTING.md), and the [roadmap](docs/roadmap.md).
