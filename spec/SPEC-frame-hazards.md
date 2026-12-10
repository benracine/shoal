# Frame validation and replay at the run boundary

A correct checksum says that the frame bytes match the checksum. It does not say that the sender or the observation origins belong to the receiving node's fleet. Reject the whole frame before mutating the receiver if the sender is outside the fleet, is the receiver itself, or any observation origin is outside the fleet. A peer may legitimately relay the receiver's own observations.

A frame launched at or before the run limit can arrive afterward. Pending arrivals must finish and carry their final outcome in the run record. The run must not advance physics or start new slots after the configured limit.

The modem format and the reference scenario do not change. Verify the node boundary independently, plus the simulator's final arrival handling for both valid and corrupted frames. Link each test to its requirement.
