# Burst loss at a fixed delivery count

Compare the order of failures on one simulated link, not the overall loss rate. Use the published two-state fit for MISSION 2013 link 21→28, segment §5, from [Chitre and Chua, Fig. 6](https://arl.nus.edu.sg/wp-content/publications/asilomar2014.pdf#page=5). The fit uses a 1-second transition step, with success-to-failure probability 0.005 and failure-to-success probability 0.044. These are model coefficients fitted to field data, not a packet trace.

Sample the model every five seconds for one hour, starting with its stationary loss probability. For each seed shuffle the same outcomes with a separate random stream. The shuffled control must preserve the exact number of transmissions and losses for each seed. Its positions are exchangeable, not strictly independent once the count is fixed. Each transmission offers a fresh observation, and the receiver begins with an observation at time zero. Report the longest loss streak and observation age immediately after each opportunity. Do not change the existing simulation, packet protocol, published replay or site.

Test the published transition probabilities at one second and the stationary probabilities, the fixed-count shuffle and deterministic output, and the age calculation on a hand-checked sequence.

## Run it

```sh
python3 scripts/field_fit_burst_order.py
python3 scripts/field_fit_burst_order.py --csv
python3 -m unittest scripts.test_field_fit_burst_order
```

With Python 3.12, the 32 paired runs each offer 720 frames five seconds apart. The ordered and shuffled versions lose exactly the same number of frames within each pair. These are medians across seeds:

| Ordering | Frames lost | Longest miss streak | Mean age | Maximum age |
| --- | ---: | ---: | ---: | ---: |
| Field-fit ordering | 73 | 16 | 2.28 s | 80 s |
| Equal-count shuffle | 73 | 2 | 0.56 s | 10 s |

A delivered frame resets age to zero at that opportunity; the age is not integrated over the seconds between attempts. Delivery has no propagation delay here. This checks how much older the latest reading can be at the same delivery count. It does not predict plume error or fleet recovery.

## Where the numbers came from

The [2014 paper](https://arl.nus.edu.sg/wp-content/publications/asilomar2014.pdf) uses packet delivery measurements from a shallow-water sea trial in Singapore. Its Fig. 6 prints fitted transition probabilities for particular links and time segments. We use one of those fits and advance it by the time between opportunities using equation (5). The five-second cadence is our choice, not a reproduction of the field transmissions. The model predicts a stationary loss fraction of about 10.2% for this particular link and segment; neither that fraction nor the burst lengths should be taken as measurements for moving gliders.

The [UnetStack handbook](https://unetstack.net/handbook/402_sim.html) separately documents built-in models that encode per-link detection and decoding probabilities from the experiments. That documentation does not expose the time-ordered outcomes, and we did not verify a publicly licensed source of the packet-by-packet trace. No UnetStack code or field logs are needed or redistributed.
