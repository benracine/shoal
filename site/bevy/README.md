# Bevy preview

This is a separate Rust crate for the reconnect replay. It uses the same recording as the JS renderer and is only built for the browser deployment, not for the simulator workspace.

With the repository's pinned Rust toolchain installed, run the recording checks:

```sh
cargo test --locked --manifest-path site/bevy/Cargo.toml
```

On Linux x86-64, run `bash scripts/build_bevy.sh output/bevy` to package the renderer. It installs the WebAssembly target and fetches the pinned, checksum-verified wasm-bindgen CLI. Pass `SHOAL_BEVY_WEB_DIR=output/bevy` to `scripts/build_site.sh` along with a local recording to enable the preview in the packaged site. Without it the JS replay still builds and runs as before.
