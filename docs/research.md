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

## Does the order of packet losses matter?

An experiment in Singapore waters measured links whose packet reception changed over time. We used one published fit from [Chitre and Chua's field study](https://arl.nus.edu.sg/wp-content/publications/asilomar2014.pdf), Figure 6, upper-right panel (link 21 to 28, segment 5). The fit gives probabilities for dropping into a bad state and getting out of it. The packets below are simulated from that fit, not packets recorded at sea.

The test offers one new reading on a single link every five seconds for an hour. Each seed produces two schedules with exactly the same number of lost packets. One uses the simulated order. In the other, the same outcomes are shuffled. A successful delivery resets the reading's age to zero in this small test.

| Median across 32 paired seeds | Field-fitted order | Same outcomes shuffled |
| --- | ---: | ---: |
| Lost packets out of 720 | 73 | 73 |
| Longest consecutive loss streak | 16 | 2 |
| Mean age just after each send opportunity | 2.28 s | 0.56 s |
| Oldest reading | 80 s | 10 s |

The difference is the time spent waiting for a usable reading, even though the receiver gets the same total number of readings. The model describes one link under one measured set of conditions. It does not validate the fleet's link model or say how its plume estimates would change. To reproduce the [64 paired rows](https://raw.githubusercontent.com/benracine/shoal/main/docs/data/acoustic-loss-order-pairs.csv):

```sh
python3 scripts/field_fit_burst_order.py --csv
```
