# Before the ship arrives

Three underwater gliders listen for North Atlantic right whales near a fictional shipping approach. One recording contains a possible call. While a ship is still outside the watch area, shore asks the gliders to send suspected whale calls before routine survey data. A submerged ridge makes some underwater links unreliable. The study asks whether peer forwarding gets enough evidence back for a person to review it sooner than direct reporting alone.

## What changes between runs

| Run | Direct gateway contact | Scheduled surface upload | Peer forwarding |
| --- | --- | --- | --- |
| Centralized star | Yes | Yes | No |
| Decentralized relay | Yes | Yes | Yes, for shore commands and source-attributed reports |

Shore issues commands in both runs; neither run delegates authority to a peer. The paired runs use identical vehicle tracks, sensor observations, terrain, contact opportunities, ship schedule, queue capacities, slot plan and 32-byte frame limit. A link disabled by the selected routing policy is different from a physical outage. Peer transmissions count against the same airtime budget as all other underwater traffic, including retries and acknowledgments. The surface fallback is the same in both runs and accounted for separately. A run without relay can legitimately win.

## What happened versus what shore knows

- Each glider samples on its own, even if disconnected or still on the original reporting policy. Prioritizing reports does not change what it heard. A glider applies the shore command exactly once when it receives it. A copy with the same command ID cannot reset local state.
- Log command issue, application and matching acknowledgment at shore as separate events. An acknowledgment only says the glider applied the command.
- Preserve source glider, observation time, call ID and review data when forwarding. Record the forwarder separately. It is possible for different peers to deliver different pieces of the same source report.
- Keep a bounded backlog while disconnected. Make retries, expiry and drops visible in the recording. Duplicate receptions cost airtime but cannot count as new calls, refresh their age, or advance completeness. Preserve a scheduled surface upload even if peer communication fails.
- Distinguish no data, partial evidence, review-ready evidence and data received after the story's deadline. A missing report never means no whales. For the first replay, the qualifying calls come from one listening glider. Do not infer a whale location or treat observations of the same call by different gliders as independent evidence.
- The review-ready condition is three distinct complete call records from one glider in a 15-minute observation window. Each record needs its observation time and enough modeled call-shape data to review. A metadata alert or a partially received record is insufficient. Three packets or copies about the same call are still one call. The model does not certify a classifier or issue vessel advisories.

## Comparison and evidence

Measure order-to-application and order-to-acknowledgment per glider. The primary measure is time from the last qualifying source call to the first review-ready evidence at shore; also report deadline success, unique records delivered, acoustic airtime and bytes, and retransmission overhead. A run with no complete evidence is undelivered, not zero delay. A completed review is separate from transport readiness.

Use three reproducible link cases: a blocked direct path with useful peer contacts, good direct contact, and a partition with no peer path before scheduled surfacing. Hold all inputs fixed *within* a pair and test each case under both policies. Publish those definitions alongside the replay, not only the most dramatic outcome. Use the same deterministic Rust recording for the comparison, viewer, published scores and release evidence.

## Acceptance checks

| ID | Check |
| --- | --- |
| W1 | Paired-run manifests agree on all exogenous inputs; the star run never forwards underwater between gliders. Each policy respects the same underwater airtime cap. |
| W2 | A relay copy cannot change command authority, apply the order twice, or turn an acknowledgment into whale evidence. |
| W3 | Out-of-order pieces through two relays combine at shore. Dropping one required piece, or substituting a duplicate call, cannot produce a ready report. |
| W4 | The recording retains original call age and origin. Replay never displays a future receipt. No contact shows unknown; no usable report is undelivered; a late complete report stays late. |
| W5 | A lost peer path does not disable the surface fallback. Good direct contact is not required to be slower than relay. Test exact deadline and observation-window boundaries. |
| W6 | The viewer reads both runs on one clock, shows actual links separately from transmission outcomes, and distinguishes command acknowledgment from partial and review-ready evidence. Caption all sound cues and keep playback intelligible when muted. |
| W7 | README, homepage, docs, requirements, API links and viewer use the same names, measurements and limits. Existing study links and recordings still work. Switch the front page only after the recorded evidence and desktop/mobile playback pass the release gate. |

### W3 split-relay verification fixture

This is a focused test, not another published run. Give shore two complete calls from the listener. Then send the third call's ending through glider B twice, followed by its beginning through glider A. The retry must not count as a second fragment or make the watch ready. The matching beginning must trigger exactly one readiness event at its arrival, preserving its original observer, call ID, and observation time.

Run the same fixture without the beginning and with a beginning that has the same call ID and observation time but names a different observer. Neither case may produce a readiness event. Exercise scheduling and delivery for both relay transmissions; do not change the public recording to make the fixture pass.

## Physical limits

The gliders listen passively. The simulation supplies synthetic calls and listening outcomes; it does not synthesize a reliable detector or determine a whale's position. A ridge can obstruct the modeled direct modem path. Reflection, refraction, diffraction and platform noise can matter in real water. Do not use the modem's obstruction flag as a model for whale-call audibility. The replay represents an hours-long watch; short playback does not imply seconds-long surfacing cycles.

The command, sound recording and ship response are fictional. The first public comparison should show when evidence became ready for human review, not count whales saved or depict a predicted collision. The 15-minute evidence rule is inspired by a [published glider monitoring workflow](https://doi.org/10.1111/conl.13102); it is not NOAA certification or a rule for actual operations.

## Local replay acceptance

A checkout shall provide one command to run the locked whale-example tests, regenerate the flagship JSON and Rerun recording, and audit the JSON before publishing either local artifact. It shall leave the previous audited files alone when testing, generation, or the audit fails, and print the artifact locations after a successful run. The audit shall report the same matched cases and times as the public study.

The optional native viewing command shall open the generated recording with the project's pinned Rerun version. A missing or mismatched viewer shall report how to proceed rather than attempting an install. No cloud runtime, full Pages build, or scenario configuration is required; dependency installation may need internet on first use. This workflow replays the fixed flagship experiment, not arbitrary operator-selected inputs.

## Rollout

1. Agree on this specification and checks without changing the public front page.
2. Build the paired Rust experiment, tests, trace links and recording/export evidence.
3. Build and audit the side-by-side Bevy replay against those recordings.
4. Align the book, API navigation, README and site; keep the ridge and earlier studies available as archived experiments. Verify the deployed result before calling it live.
