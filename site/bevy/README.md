# Bevy preview

This is a separate Rust crate for the reconnect replay. It uses the same recording as the JS renderer and is only built for the browser deployment, not for the simulator workspace.

With the repository's pinned Rust toolchain installed, run the recording checks:

```sh
cargo test --locked --manifest-path site/bevy/Cargo.toml
```

On Linux x86-64, run `bash scripts/build_bevy.sh output/bevy` to package the renderer. It installs the WebAssembly target and fetches the pinned, checksum-verified wasm-bindgen CLI. Pass `SHOAL_BEVY_WEB_DIR=output/bevy` to `scripts/build_site.sh` along with a local recording to enable the preview in the packaged site. Without it the JS replay still builds and runs as before.

## Before the ship arrives (release candidate)

The whale watch scene shows both modem networks on a single clock. The drawing is schematic: the simulator supplies contact opportunities and synthetic call records, not vehicle positions or modeled sound paths. The browser replay and optional Rerun viewer use recordings from the same Rust invocation:

```sh
mkdir -p output/whale
cargo run --locked -p shoal-sim --example whale_watch -- \
  output/whale/whale-recording.json output/whale/whale-watch.rrd
python3 scripts/check_whale_recording.py output/whale/whale-recording.json
python3 scripts/check_whale_rrd.py output/whale/whale-watch.rrd output/whale/whale-recording.json
```

To preview a flagship cutover locally, pass `SHOAL_WHALE_WATCH_DIR=output/whale` to the normal Pages build, in addition to the Bevy directory with the earlier ridge recording. Without the flag the public homepage and book order are unchanged. Before deploying, review the shared header, both renderers, the story at the ship deadline, and the archived experiment links on phone and desktop.
