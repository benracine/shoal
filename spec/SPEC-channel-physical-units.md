# Units at the acoustic timing boundary

Compute propagation delay as length divided by speed, with both quantities and the result checked by Rust through `uom`. Pass a length into the timing method. The first callers are the main simulator and the reconnect experiment, which still get their distance from existing metre-based geometry.

Keep airtime, scheduling timestamps and frame bytes unchanged. Convert the time back to milliseconds once, then retain the original single-precision millisecond rounding. The float rounding is part of replay compatibility, not a claim about the precision of sound speed. The speed remains fixed at 1,500 m/s. The same distance and byte count must produce the same arrival time as before, including endpoints and rounding ties.

Start here rather than changing every type at once. Next candidates are modem range and geometry, then motion (speed, distance and step time). Keep the wire grid and recorded fields as explicit conversion boundaries. Do not give normalized sensor readings physical concentration units without a calibrated model.
