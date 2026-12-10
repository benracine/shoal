# Spec: Bevy replay preview

The reconnect page keeps its existing JS renderer as the default. A secondary link opens a Bevy preview in the same website. It reads the same `reconnect-replay.json` and does not run the simulator in the browser.

- Show the same six gliders, plume-center marker, estimates, and successful receptions at each recorded slot. The plume marker is drawn on a reference plane, not a volume; exaggerate depth by 4× as in the JS view.
- Let readers choose either recording, seek to the same split, plume change, and reconnection, and compare west-group error and missing estimates on the same timeline.
- The Guided camera starts wide, dives alongside a west glider at the split, circles below the plume marker as the source moves, goes wide at reconnection, and follows an east glider before pulling back. Shots track actual replay positions. Seeking to the same time and recording gives the same view. Keep Top view and Orbit available.
- Verify close-shot framing, clearance, and continuity against both recordings in the Bevy crate tests. The camera must not jump when the source moves. It shows the recorded marker, not a new concentration field.
- Use the same shot timings and subjects in the default JavaScript replay. In close shots, scale glider symbols with distance and clip trails and links behind the lens. Timeline, recording tabs, and scores keep their existing behavior.
- Keep a link back to the original replay when WebAssembly or WebGL2 fails to start. Pages publishes the preview only with the matching compiled renderer.
