# shoal

Shoal is a Rust simulation of twelve underwater gliders tracking a drifting chemical plume. They share an [80-bit-per-second acoustic link](https://acomms.whoi.edu/micro-modem/), and each glider can send 32 bytes about once every two minutes. Each has to decide which readings to send so the others can estimate where the plume is.

<p align="center">
  <img src="docs/images/shoal-rerun.gif" alt="Rerun playback of twelve gliders tracking a drifting plume: ocean view, picture error, status age, and channel charts" width="720" />
</p>

## Result

Value per byte had the lowest median error at every loss setting in the 100-seed comparison. Freshest-first was close; round-robin was well behind. The [Results page](https://benracine.github.io/shoal/ops.html) explains what the chart measures and what it leaves out.

<p align="center">
  <img src="docs/images/strategy-sweep.svg" alt="Line chart of median picture error versus frame loss for value per byte, freshest-first, and round-robin" width="720" />
</p>

<p align="center">
  <img src="docs/images/strategies.svg" alt="Three packing strategies for a 32-byte frame: round-robin, freshest-first, and value per byte" width="720" />
</p>

## Run

Watch a [recorded run](https://benracine.github.io/shoal/) or generate one locally:

```sh
just chart  # refresh the README chart
just sim    # 12 h scenario → output/shoal.rrd
just sweep  # CSV + Parquet across seeds and loss rates
just view   # open in the Rerun web viewer
```

## Read more

Start with the [overview](docs/overview.md), then read the [scenario](docs/scenario.md) and [results](https://benracine.github.io/shoal/ops.html). The [docs index](docs/README.md) lists the code and requirements references.
