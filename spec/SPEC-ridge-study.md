# Ridge study

A shore operator changes one survey glider's sample cadence while it passes behind a submerged ridge. At the same time, the gliders keep sharing observations with whichever peers they can hear. The question is what the shore operator and the fleet can know while the acoustic paths disagree.

## One run, three views of the same events

- **Command.** The shore station sends one addressed command to set a sample cadence. A send is not evidence that the command was applied. The operator learns the applied cadence from a matching report from the addressed glider.
- **Telemetry.** The display shows the reported cadence and the age of the last sample or status report, using its source time rather than its receive time. An older status cannot replace a newer one. If confirmation has not arrived, show that the result is unknown, even if another link is healthy.
- **Peer observations.** The gliders continue local sampling and peer exchange on the links that still work. Show one observation reaching a neighbor while the operator has no current report from the target. If the recording shows a later forwarded observation, identify its original source, not just the forwarding glider.

## Experiment controls

Run the same prescribed paths, seed, slot plan, command, and observation inputs with the ridge effect on and off. The terrain changes acoustic path availability in this comparison; it does not silently change the current, plume transport, or glider steering. Account for commands and status reports in the slot and byte budget. Do not assume commands can follow peer routes unless modeled and reported explicitly.

The first model is a synthetic ridge and a direct-path clearance approximation. A path intersecting the ridge is obstructed in the model. Real sound can refract, reflect, or diffract around an obstacle; this is not a prediction of absolute range or a fit to sea-trial data. Use the same model output to drive the Bevy terrain, slots, and link overlays. Report real recorded receptions separately from path availability: no send is not a dropped packet.

## Acceptance checks

| Check | Expected result |
| --- | --- |
| Before shadowing | The target's status and normal peer traffic can arrive. |
| While shadowed | At the same point in the timeline, the shore-to-target direct path is obstructed and at least one peer link still delivers. The target's report ages without being silently refreshed by someone else's status. |
| On command send | The operator view does not show applied until it receives a matching report. Repeating the command ID does not apply it twice. |
| After contact returns | Show the first relevant successful reception and the first displayed state change separately. A delayed older report cannot replace a newer one. |
| Ridge disabled | Same paths, seed, slot plan, and command. The additional direct-path obstruction disappears; all other drop reasons still apply. |
| Bevy parity | At each marked beat, the 3D panel shows the same source times, statuses, and packet outcomes as the Rust recording. |
| Public entry | The site and GitHub lead with this study only after the playback and evidence pass. Prior studies go under Earlier experiments with existing URLs and recordings preserved. |

## Presentation

Open on a side-on view with the ridge crest in frame. Label the shore station, the commanded glider, and one peer. At the shadowing beat, hold the camera long enough to see one obstructed path and one successful reception. Keep three small views beside the scene: command state, latest reported telemetry, and the observation's path. The viewer replays one recorded Rust run; the flat-bottom control belongs under the results, not as a second introductory storyline.
