# Ridge study

A fleet of underwater gliders surveys a drifting tracer plume. The gliders sample on their own. During the survey, a shore operator asks the whole fleet to sample twice as often. Only one glider can hear shore at first. A submerged ridge blocks some direct paths but leaves others open. The study follows when each glider changes its sampling rate and when shore finds out.

## Command and telemetry

- Shore originates the command. Peers relay it under the original identifier and cannot change its contents. A glider keeps its old cadence until it receives the command, then applies it once. Duplicate copies do not restart its sampling schedule.
- Gliders continue their local survey when disconnected. Peers can carry science observations and applied-status reports back to a glider that can reach shore. A forwarded report identifies the glider that produced it and the forwarding glider separately.
- Shore keeps a separate record for each glider. Sending a command, delivering it, applying it, and confirming it at shore are distinct events. A glider is confirmed only after shore receives that glider's matching applied-status report.
- Show report age from its source timestamp, not its arrival time. Duplicates and out-of-order reports cannot make stale data look fresh or roll back the displayed state. Missing status is unknown, not a failure to apply.

## Experiment controls

Use identical paths, seed, slot plan, command, and underlying plume inputs in the ridge and flat-bottom runs. The ridge changes acoustic path availability, not steering, currents, or plume transport. Different sampling rates can change the observations collected. Commands, relayed reports, and observations share one slot and 32-byte frame budget in each run.

The ridge is synthetic and the channel checks direct-path clearance. A direct path intersecting the terrain is obstructed. Real sound can refract, reflect, or diffract; this model does not predict a specific modem's range. Draw the terrain from the recorded geometry, and distinguish path availability from recorded transmissions and receptions. An unused slot is not a lost packet.

## Acceptance checks

| Check | Expected result |
| --- | --- |
| Direct receipt | Exactly one glider receives the command directly at the start; others continue at the original cadence. |
| Staggered adoption | At least one glider applies on peer receipt. Another remains at the original cadence during the obstruction and applies later. A duplicate cannot reset cadence. |
| Science during loss | A glider keeps sampling locally during the interruption, and at least one working peer link carries an observation while a direct path is blocked. |
| Delayed confirmation | At a marked beat a glider is already sampling faster but its shore status is still unconfirmed. Shore later confirms it from that glider's report relayed through a peer. |
| Report freshness | A duplicate or older report cannot overwrite newer telemetry or refresh its displayed source age. Forwarder changes do not change origin. |
| Matched control | With the ridge disabled, no path is rejected for terrain. Paths, initial conditions, slot plan and command are unchanged. |
| Bevy parity | Terrain, marked events, per-glider cadences and shore confirmations match the Rust recording. At any paused time, no event from the future appears. |
| Public entry | Lead with this study only after playback works; preserve the earlier studies, recordings and URLs. |

## Presentation

Start side-on so the ridge and the gliders on either side are visible. Follow one change on one clock: shore requests faster sampling, one glider passes the command along, and confirmation takes a different route back. Show the fleet's actual state next to what shore has heard. Keep the flat-bottom comparison with the results rather than making it a second opening story.
