# Research

Field numbers behind the models. Scenario defaults that use these numbers live in the [scenario](scenario.md); the packing lesson is in the [overview](overview.md). Numbers marked **in model** drive the reference run and the channel. Numbers marked **deferred** apply only if a cut feature returns. Gaps that still need a primary source are marked **unverified**.

| Topic | Number | Status | Notes |
| --- | --- | --- | --- |
| Acoustic rate | 80 bps (WHOI Micro-Modem FSK Rate 0) | in model | [WHOI Micro-Modem](https://acomms.whoi.edu/micro-modem/); FH-FSK packet ~3.9 s, ~5 s with cycle-init |
| Frame size | 32 bytes (modem family 32-256) | in model | Project targets the low end so one turn fits one Rate-0 style packet |
| Frame loss | 20-50% field; sweep 0 / 10 / 30 / 50% | in model | Loss from noise, multipath, range fading, and motion while a long packet is in the water; see [How they talk](scenario.md#how-they-talk) |
| Acoustic latency | ~0.67 s/km (sound ~1.5 km/s) | in model | Used for in-water delay on the shared channel |
| Acoustic range | 2-6 km field; 5 km in scenario | in model | Scenario uses 5 km |
| Channel access | one shared half-duplex channel; TDMA slots ~10 s | in model | Twelve vehicles → ~2 min between sends |
| Higher modem rates | up to ~5 kbps PSK on the same modem | deferred | Not used in the reference run |
| Energy per message | field cost exists | deferred | Not scored in the sim yet |
| Satellite uplink | Iridium SBD ~340 B up / 270 B down, 10-30 s | deferred | Gliders only receive commands when they surface |
| Glider speed | 0.25-0.35 m/s through water; scenario 0.3 m/s | in model | Heading changes only at dive boundaries (every 3-6 h) |
| Currents | vehicles struggle above ~0.4 m/s | in model | Eddy peak 0.2 m/s at 3 km radius |
| Position uncertainty | grows while submerged | deferred | Not yet a first-class state in the picture |
| Plume scale | tens of km long, ~2 km wide, drift 0.05-0.3 m/s, patchy | in model | Scenario uses a patchy Gaussian replaced every 4 h |
| Fleet size | largest fielded coordinated glider fleets ~10 | in model | Scenario uses 12 |

<!-- TODO: attach a primary source link for each row still marked unverified or deferred before treating those rows as publishable claims. -->
