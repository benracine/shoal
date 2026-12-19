# Recovering when Rerun does not open

The same case and replay clock shall remain usable in Replay even if the native viewer cannot start.

- Rerun has a 20-second deadline for startup, opening the recording, and seeking. A stalled promise must not permanently block later selections. On failure the view offers a retry and points back to Replay, which remains immediately selectable.
- Leaving Rerun cancels its pending attempt. Retrying or selecting a different case after a failure can start a new viewer. A late completion from a retired viewer cannot display a stale case or overwrite the visible status.
- A successful case switch retains the selected watch time. The tests shall inject stalled startup and recording-open calls, exercise recovery, and release an old attempt after a fresh success.
- This makes failures recoverable when the browser remains responsive. It does not establish what caused a given public timeout.
