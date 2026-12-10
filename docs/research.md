# Research

The acoustic link is based on the [WHOI Micro-Modem](https://acomms.whoi.edu/micro-modem/). Its low-rate mode is the reference for the 80-bit-per-second link and the small frame budget. The simulator uses a fixed schedule and a simplified delivery model; it does not emulate the modem.

| Model choice | Basis |
| --- | --- |
| 80 bits/s and 32-byte frames | WHOI Micro-Modem low-rate mode is the reference. |
| 1.5 km/s sound speed | The model uses a constant speed rather than a depth- or temperature-dependent profile. |
| 5 km cutoff; 0%, 10%, 30%, and 50% frame-loss settings | Scenario inputs. The sweep varies loss to compare the packing rules; these rates are not measurements from a Shoal deployment. |
| 12 vehicles, 0.3 m/s through-water speed, and three-hour tracker dives | Simulation inputs. The project does not use a measured glider trajectory. |
| Circular current and a plume replaced every four hours | Synthetic conditions. The model knows the plume center at every tick so it can score each estimate. |

The [scenario](scenario.md) lists the full run settings. Energy use, depth-dependent sampling, and real ocean data are outside this experiment.
