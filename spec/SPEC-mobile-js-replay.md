# JavaScript replay on phones

On phones, place the existing playback and event controls directly above the JavaScript scene so seeking does not move it away. Below the scene, show both loss patterns' measurements at the shared time, including the hidden scene's west-group error, missing estimates, and recovery status. Do not add a second playback state or announce each frame.

## Shared replay player

Both 3D renderers place Play/Pause, elapsed time, an event menu and the scrubber above the scene at every width. Event marks at split, plume change and reconnect are visible on the track; menu items provide a touch- and keyboard-friendly way to select those events. Camera options use one labeled segmented control beside the scene. Play, seeking, camera changes and recording selection still use the renderer's existing clock. The mobile JavaScript and all Bevy layouts show both recordings' scores at that clock time, even when only one scene is visible. Reuse the same score calculation on the recorded frames. Describe the glider markers, plume estimate, and depth scale next to the scene. The Canvas and Bevy renderers and recording format do not change.

## Inspect and share a moment

Both players advance one simulation second per wall-clock second at 1×; 10× and 60× use the same scale in both browsers. Show simulated time and the last 10-second recorded sample separately. A pause or step always stops playback. A link copies the paused moment, active recording, speed and camera, including orientation for Orbit. A renderer switch carries the same state where supported. Reduced motion starts with a fixed top view unless the reader chooses a camera. Presentation mode enlarges the scene without losing playback or exit controls.

The reader can inspect all six gliders using recorded position, depth and plume estimates. Name the west estimates included in reported error. Describe the first paired blackout send slot at or after reconnect where east-to-west deliveries add observations. Show sender, receivers and counts; the packed replay does not record observation ages, packet bytes, or precise per-packet arrival times. Do not claim that a recorded delivery caused recovery. Explain the 1 km model grid and the north direction on a fixed top view. A Bevy startup failure or delay leaves an independent JavaScript link at the same paused moment.
