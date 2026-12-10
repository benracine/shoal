#!/usr/bin/env bash
# Build the pinned preview separately from the simulation workspace.
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:?pass an output directory}"
manifest=site/bevy/Cargo.toml
version=0.2.130
archive="wasm-bindgen-$version-x86_64-unknown-linux-musl"
checksum=9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f

tool_dir="$(mktemp -d)"
trap 'rm -rf "$tool_dir"' EXIT
curl --fail --silent --show-error --location --retry 3     "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/$archive.tar.gz"     --output "$tool_dir/$archive.tar.gz"
(cd "$tool_dir" && printf '%s  %s\n' "$checksum" "$archive.tar.gz" | sha256sum --check -)
tar -xf "$tool_dir/$archive.tar.gz" -C "$tool_dir" "$archive/wasm-bindgen"
rustup target add wasm32-unknown-unknown
cargo test --locked --manifest-path "$manifest"
cargo build --locked --manifest-path "$manifest" --target wasm32-unknown-unknown --release
target="$(cargo metadata --manifest-path "$manifest" --no-deps --format-version 1 |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
mkdir -p "$out"
"$tool_dir/$archive/wasm-bindgen" --target web --no-typescript --out-dir "$out"     "$target/wasm32-unknown-unknown/release/shoal_bevy_preview.wasm"
test -s "$out/shoal_bevy_preview.js"
test -s "$out/shoal_bevy_preview_bg.wasm"
