# JavaScript replay on phones

On phones, place the existing playback and event controls directly above the JavaScript scene so seeking does not move it away. Below the scene, show both loss patterns' measurements at the shared time, including the hidden scene's west-group error, missing estimates, and recovery status. Do not add a second playback state or announce each frame.

## Shared replay player

Both 3D renderers place Play/Pause, elapsed time, an event menu and the scrubber above the scene at every width. Event marks at split, plume change and reconnect are visible on the track; menu items provide a touch- and keyboard-friendly way to select those events. Camera options use one labeled segmented control beside the scene. Play, seeking, camera changes and recording selection still use the renderer's existing clock. The mobile JavaScript and all Bevy layouts show both recordings' scores at that clock time, even when only one scene is visible. Reuse the same score calculation on the recorded frames. Describe the glider markers, plume estimate, and depth scale next to the scene. The Canvas and Bevy renderers and recording format do not change.
