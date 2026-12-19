# Bevy close-up for whale watch

Keep the full paired overview as the starting view. Add an optional close-up of the peer relay so a viewer can see where the ridge sits and follow the evidence while it is being delivered. This is a schematic, not a camera recording, a sound ray, or a change to the model.

- A visitor can switch between the paired overview and an explicitly labeled peer-relay close-up without changing the selected case or time.
- In close-up, frame the latest recorded evidence delivery on the relay side. Prefer the hop to shore if that transmission had more than one recipient. With no delivered evidence in the current frame, show the listening glider and ridge without inventing a packet or carrying over an earlier route after a backward seek.
- Only real recipients get packet lines and endpoint rings. In the reduced-motion case, the camera snaps rather than gliding and the packet marker remains still on the current route.
- Change terrain and glider silhouettes only to make the network easier to read. Glider C remains amber; message categories keep their existing colors. Terrain and positions remain schematic for all cases.
- The Bevy scene remains opt-in. The default comparison, recording and Rerun views are unchanged. Verify both camera modes with the browser renderer at phone and desktop widths.
