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

This is a comparison of delivery policies on three scripted contact traces. It does not compute how sound bends around terrain or model vehicle motion. The watch retains its small set of calls through the scheduled upload; it does not estimate real-world queue expiry or detector performance. The calls and contact opportunities are synthetic, and the network drawings are schematics rather than measured tracks. The simulator neither locates a whale nor predicts a collision. The evidence threshold is inspired by [a published glider monitoring study](https://doi.org/10.1111/conl.13102); it is not an operational rule or a test of a real detector.

The [study specification](../spec/SPEC-whale-watch.md) defines the full acceptance checks, including which effects the current prototype still leaves out.

To see how the order and the evidence travel, read [How the messages move](whale-watch-architecture.md). To check the result against the requirements, read [How we checked it](whale-watch-verification.md).
