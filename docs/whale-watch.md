# Before the ship arrives

A ship is 42 simulated minutes from entering a right whale listening area. Three underwater gliders are already on watch. Shore tells them to send suspected whale calls ahead of routine survey data, but the glider that hears the calls cannot reach shore underwater. The question is whether the other gliders can get those calls back in time for someone to review them.

## The two runs

The direct-only fleet sends straight to shore when a link is available. The relay fleet can also hold messages and forward them when another glider comes within contact. Shore still issues the order in both runs; the relays cannot issue new orders. The listener continues to record even if it never hears the order. Both fleets can upload when the listener surfaces at 58:00.

The calls, link opportunities, ship deadline and underwater airtime budget are the same within each pair. Each underwater attempt uses a 32-byte frame, including an unsuccessful attempt. Both arms spend 390 slots; the ridge runs spend 195 of those slots repeating a packet in the direct-only arm and 241 with forwarding. A repeat is counted once per transmission, regardless of how many neighbors receive it. The three conditions below change which links are available, not what the listening glider hears.

## What arrives at shore

| Contact condition | Direct only | Peer relay |
| --- | ---: | ---: |
| Ridge shadow with brief relay contacts | 58:00 | 37:50 |
| Clear direct contact | 37:20 | 37:20 |
| No underwater route for the listener | 58:00 | 58:00 |

These are elapsed times from the start of the watch. In the ridge case, relay delivery gives shore 4 minutes and 10 seconds before the modeled ship arrival. Direct delivery comes 16 minutes after it. The other two cases tie: there's no need to relay when a direct path works, and a relay cannot invent a path when the listener cannot reach another node.

An order receipt says the listening glider applied the instruction. It doesn't contain a call. Shore needs both pieces of each of three distinct calls from the same glider within a 15-minute observation window. At 37:49 the relay run has two complete calls and part of a third. The last fragment reaches shore one second later. The last original call was recorded at 36:00. In the ridge case the review-ready delay from that call is 1:50 with relay and 22:00 direct only.

## What this shows, and what it doesn't

Shoal answers one question: given the same suspected calls and the same chances to send them, how long does each policy take to get enough evidence to shore? The ridge changes which modem links are available in a script. The drawings are schematics, not measured glider tracks or predictions of how sound travels. The model uses short synthetic pitch traces, not whale audio or a detector. Both runs retain all three calls for the surface upload; the simulation does not account for reports piling up or expiring at sea.

### How a real watch works

In [one published field study](https://doi.org/10.1111/conl.13102), gliders recorded sound and ran a detector and classifier on board. They sent selected detections to shore when they surfaced, roughly every four hours, for an analyst to review. The study's definite-detection category required at least three characteristic rising calls in a 15-minute tally, including at least one classified by the onboard system. Shoal borrows the scale of that evidence check, not the classification or review process. The upload at 58:00 is a scenario input, not a claim about real surfacing intervals.

**Ready for review does not mean a whale was detected.** The replay cannot locate a whale, tell a ship what to do, or establish that an area is clear. Even a functioning acoustic monitor cannot hear a silent animal, as [NOAA's passive acoustic data notes](https://www.fisheries.noaa.gov/resource/data/passive-acoustic-cetacean-map) explain. [NOAA's vessel guidance](https://www.fisheries.noaa.gov/national/endangered-species-conservation/reducing-vessel-strikes-north-atlantic-right-whales) distinguishes voluntary Right Whale Slow Zones, which may follow acoustic detections, from mandatory seasonal speed restrictions. The 42:00 deadline is fictional; Shoal neither issues a notice nor models a ship's response.

### What would need testing at sea

First, check the scripted links against independent modem logs from comparable operations, including failed sends and actual surfacing intervals. Separately, compare real detection reports with analyst-reviewed recordings, including missed calls and false detections. Finally, measure how long review and official notification take. Shoal has not passed any of those field checks. Its 4:10 margin is time left in this simulation, not an estimate of how much time anyone would have to act at sea.

The [engineering study design in StrictDoc](../requirements/whale-watch-design.sdoc) defines the full acceptance checks, including which effects the current prototype still leaves out.

To see how the order and the evidence travel, read [Whale-watch architecture](whale-watch-architecture.md). To check the result against the requirements, read [How we checked it](whale-watch-verification.md).
