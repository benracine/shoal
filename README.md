# shoal

Twelve underwater gliders share one acoustic channel at **[80 bits per second](https://acomms.whoi.edu/micro-modem/)** (WHOI Rate-0 style). Frames are 32 bytes. Loss can reach 50%. After dive there is no control room.

Roles are fixed before launch (who surveys, who chases). Each vehicle builds its own fleet picture from local sensing and whatever peer data arrives. Radio does not work in seawater, so the fleet takes turns on sound; noise, echoes, and distance drop many frames ([why](docs/scenario.md#how-they-talk)). The name **shoal** is literal: like a fish shoal, the vehicles keep a usable picture with no leader in the water.

On each turn a glider must choose which observations fit in those 32 bytes so peers can still track the plume.

<p align="center">
  <img src="docs/images/shoal-rerun.gif" alt="Rerun playback of twelve gliders tracking a drifting plume: ocean view, picture error, status age, and channel charts" width="720" />
</p>

## Result

Across 100 seeds and four frame-loss rates, **value per byte** keeps median picture error lowest. Round-robin is roughly twice as far from the truth; freshest-first is close but still behind.

<p align="center">
  <img src="docs/images/strategy-sweep.svg" alt="Line chart of median picture error versus frame loss for value per byte, freshest-first, and round-robin" width="720" />
</p>

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Run

Viewer: [benracine.github.io/shoal](https://benracine.github.io/shoal/). Results (packing chart) live under docs.

```sh
just sim    # 12 h scenario → output/shoal.rrd
just view   # open in the Rerun web viewer
just sweep  # CSV + Parquet across seeds and loss rates
just chart  # refresh the README chart
```

## Read more

Follow the [docs reading path](docs/README.md): [principles](docs/principles.md) → [overview](docs/overview.md) → [results](site/ops.html) → [scenario](docs/scenario.md) → [architecture](docs/architecture.md) → [requirements](https://benracine.github.io/shoal/requirements/) → [research](docs/research.md) → [decisions](docs/adr/) → [roadmap](docs/roadmap.md) → [contributing](CONTRIBUTING.md).
