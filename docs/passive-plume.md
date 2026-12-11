# When the plume source moves

At minute 30, the west source shuts off and a new source starts 750 m east. In the reset comparison, the old plume disappears as soon as the new source starts. In the history comparison, the dissolved material stays where it is. The eddy keeps carrying it while it spreads and gets more dilute. Clearing the old plume gives us a comparison case to measure the effect of retaining past releases. It is not a physical model for what happens when a source shuts off. The two panels use the same current, releases, and color scale.

## What the model does

Each minute the source releases a patch containing 6 kg of tracer. A patch starts with a Gaussian profile: the center is most concentrated, and the concentration falls with distance. Each patch moves with the current at its center and spreads at a horizontal diffusivity of 5 m²/s. Spreading lowers its peak without removing mass. Where the old and new releases overlap, add their concentrations.

The maps show a 2.72 km square around the release sites. Teal is tracer from the west source, orange is tracer from the east source, and the two colors combine where both contribute. These are amounts spread over an area, in milligrams per square meter, not concentrations per liter. The chart measures both comparisons at the same fixed point halfway between the sources.

## What happened

At the switch, the west source had released 180 kg. The first east release added 6 kg. The history model therefore had 186 kg in the water, while the reset comparison showed just 6 kg. Nothing was removed from the history model.

Ten minutes later, the fixed midpoint probe read 129 mg/m² in the history model and 25 mg/m² in the reset. The extra 104 mg/m² came from the earlier release. At the west probe, the old tracer fell from 872 mg/m² at the switch to 219 mg/m² by the end, even though its mass stayed at 180 kg. The material spread and moved away from the probe.

![At 40:00, the midpoint probe reads 129 milligrams per square meter with the old tracer retained, versus 25 when it is cleared. The old tracer accounts for the 104 milligram difference.](images/passive-plume-still.svg)

## Run it

```sh
cargo run --locked -p shoal-sim --bin passive_plume
```

Open `output/passive-plume/passive-plume.rrd` in Rerun. Set the clock to **40:00** to read the midpoint probe at the exact comparison shown above, or step through **30:00** to see the sources switch. The left panel retains the first release history; the right panel isolates what the tracer would look like if that history had been erased. The raw values are in `output/passive-plume/probes.csv`.

## Limits

This is a comparison of two source treatments in one synthetic ocean. The diffusivity is a chosen model input, not a field estimate. The patches stay circular, so the model does not resolve how shear stretches them into filaments. There is no vertical mixing, chemistry, or coastline. The plot covers a finite area, but the mass sums include the entire modeled tracer, even outside that view. The original Shoal and reconnect runs are unchanged.
