# Reconnect replay artifact

The paired replay consists of a Rerun recording and a compact browser recording. The build publishes a receipt next to them. The receipt says which source revision built the site, records the public pair’s seed and settings, names the browser layout, and stores the byte length and SHA-256 of the two actual published files. Figures from other runs do not belong in this receipt.

## Browser layout: shoal-reconnect-v1

The top-level keys are partition (fleet blackout) and independent (scattered loss). Each run has recovery_s (seconds since reconnect, or null if it never recovered) and frames. Frames are ordered, beginning at 0 seconds and advancing by 10 seconds through 3600 inclusive.

Each frame contains these entries in order:

1. True plume east position, in meters.
2. True plume north position, in meters.
3. One row per glider in ID order (IDs 0–2 west and 3–5 east). Each row contains east position, north position, depth (positive down), estimate east, and estimate north, all in meters. Both estimate fields are null when unavailable.
4. Cross-group transmission rows logged at this sample. A row contains sender ID, receiver ID, delivered (1 or 0), and count of new observations at the receiver. This format does not record the contents of the individual readings.

The packer in scripts/pack_reconnect_viewer.py reads the Rust simulation's estimates and contacts CSVs. JavaScript and Bevy share the resulting browser recording. Changing the meaning, order, or units of existing fields requires a new schema name and a corresponding reader update.
