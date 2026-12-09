# Research notes

Field numbers behind the models. The acoustic numbers drive the channel model; the rest apply only if a cut feature returns.

- **Acoustic comms:** 32–256 byte frames, 80 bps to ~5 kbps, 20–50% loss, ~0.67 s/km latency, one shared half-duplex channel (TDMA slots ~10 s), 2–6 km range, energy cost per message. The project’s 80 bps / 32-byte target is the WHOI Micro-Modem [FSK Rate 0](https://acomms.whoi.edu/micro-modem/) packet (FH-FSK, ~3.9 s packet / ~5 s with cycle-init); higher PSK rates on the same modem reach ~5 kbps when the channel allows. Loss comes from noise, multipath echoes, range fading, and motion while a long packet is still in the water—see [How they talk](scenario.md#how-they-talk).
- **Satellite comms:** Iridium SBD, 340 B up / 270 B down, 10–30 s latency; gliders only receive commands when they surface
- **Vehicle physics:** gliders 0.25–0.35 m/s, heading changes only at dive boundaries (every 3–6 h), can't beat currents over ~0.4 m/s, position uncertainty grows while submerged
- **Environment:** plume tens of km long, ~2 km wide, drifting 0.05–0.3 m/s, patchy rather than a smooth blob
- **Fleet size:** the largest fielded coordinated glider fleets are around 10 vehicles, which sets the 12-vehicle scenario

<!-- TODO: add a source link for each remaining number before publishing. -->
