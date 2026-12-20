#!/usr/bin/env bash
# Build the GitHub Pages artifact: embedded Rerun viewer, docs, requirements,
# with the reference, paired reconnect, and archived recordings (never committed).
set -euo pipefail

cd "$(dirname "$0")/.."

RRD="${1:-output/shoal.rrd}"
PAIR="${2:-output/reconnect/reconnect-paired.rrd}"
LEGACY_PAIR="${3:-$(dirname "$PAIR")/reconnect-paired-legacy.rrd}"
RERUN_VERSION="$(sed -n 's/^rerun_version := "\(.*\)"/\1/p' justfile | head -n 1)"
VIEWER_SRC="site/node_modules/@rerun-io/web-viewer"

if [ -z "$RERUN_VERSION" ]; then
    echo "error: justfile does not define rerun_version" >&2
    exit 1
fi
if [ ! -f "$RRD" ]; then
    echo "error: missing recording at $RRD (run: cargo run --release -p shoal-sim)" >&2
    exit 1
fi

if [ ! -f "$PAIR" ]; then
    echo "error: missing paired recording at $PAIR (run: cargo run --release --locked -p shoal-sim --bin reconnect -- --paired-only)" >&2
    exit 1
fi

if [ ! -f "$LEGACY_PAIR" ]; then
    echo "error: missing legacy paired recording at $LEGACY_PAIR (run: cargo run --release --locked -p shoal-sim --bin reconnect -- --paired-only)" >&2
    exit 1
fi

(cd site && npm ci)

rm -rf site/dist
mkdir -p site/dist/vendor/web-viewer

cp site/index.html site/main.js site/viewer-links.js site/style.css site/docs-keys.js \
    site/ops.html site/ops.css site/ops.js site/strategy-sweep.svg \
    site/reconnect-viewer.html site/reconnect-viewer.js site/replay-scores.js site/reconnect-replay.json site/reconnect-40m.webp site/dist/
(cd site && npm run build:reconnect && npm run build:shell)
cp "$RRD" site/dist/shoal.rrd
cp "$PAIR" site/dist/reconnect-paired.rrd
cp "$LEGACY_PAIR" site/dist/reconnect-paired-legacy.rrd
cp docs/images/shoal-rerun.gif site/dist/shoal-rerun.gif
printf '%s\n' "$RERUN_VERSION" > site/dist/rerun-version.txt

# Prebuilt ESM + wasm from the pinned npm package (same release as the SDK).
cp "$VIEWER_SRC/index.js" "$VIEWER_SRC/re_viewer.js" "$VIEWER_SRC/re_viewer_bg.wasm" \
    site/dist/vendor/web-viewer/

if [ -z "${SHOAL_RUSTDOC_DIR:-}" ]; then
    RUSTDOCFLAGS="-D warnings --default-theme=ayu" cargo doc --workspace --lib --no-deps --locked
    target_dir="$(cargo metadata --no-deps --format-version 1 |
        python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
    SHOAL_RUSTDOC_DIR="$target_dir/doc"
fi
test -f "$SHOAL_RUSTDOC_DIR/shoal_sim/index.html"
mkdir -p site/dist/rustdoc
cp -R "$SHOAL_RUSTDOC_DIR"/. site/dist/rustdoc/
if [ -n "${SHOAL_PASSIVE_PLUME_DIR:-}" ]; then
    cp "$SHOAL_PASSIVE_PLUME_DIR/passive-plume.rrd" site/dist/
    cp "$SHOAL_PASSIVE_PLUME_DIR/probes.csv" site/dist/passive-plume-probes.csv
fi
if [ -n "${SHOAL_NAVIGATION_DRIFT_DIR:-}" ]; then
    cp "$SHOAL_NAVIGATION_DRIFT_DIR/navigation-drift.rrd" site/dist/
    cp "$SHOAL_NAVIGATION_DRIFT_DIR/samples.csv" site/dist/navigation-drift-samples.csv
    python3 scripts/chart_navigation_drift.py site/dist/navigation-drift-samples.csv site/dist/navigation-drift.svg
fi
python3 scripts/render_docs.py site/dist/docs site/dist/index.html site/dist/reconnect-viewer.html site/dist/rustdoc
# Results board body is hand-authored; chrome / meta / pager come from DOC_NAV.
python3 scripts/inject_ops_chrome.py site/dist/ops.html

reqs_out="$(mktemp -d)"
trap 'rm -rf "$reqs_out"' EXIT
# Export from the repo root so @relation markers in crates/ and scripts/
# feed the matrix and source-file views (strictdoc_config.py).
strictdoc export . --config strictdoc_config.py --output-dir "$reqs_out" --no-parallelization > /dev/null
mkdir -p site/dist/requirements
if [ -d "$reqs_out/html" ]; then
    cp -R "$reqs_out/html/." site/dist/requirements/
else
    cp -R "$reqs_out/." site/dist/requirements/
fi
python3 scripts/inject_reqs_chrome.py site/dist/requirements

if [ -n "${SHOAL_BEVY_WEB_DIR:-}" ]; then
    mkdir -p site/dist/bevy-runtime
    cp "$SHOAL_BEVY_WEB_DIR"/shoal_bevy_preview{.js,_bg.wasm} site/dist/bevy-runtime/
    cp site/bevy/bevy-preview.{js,css} site/dist/
    if [ -s "$SHOAL_BEVY_WEB_DIR/ridge-study.json" ]; then
        cp site/bevy/ridge.{html,js,css} "$SHOAL_BEVY_WEB_DIR/ridge-study.json" site/dist/
        PYTHONPATH=scripts python3 - <<'PYTHON'
from pathlib import Path
from render_docs import WHALE_WATCH, insert_site_header

dist = Path("site/dist")
home = dist / "index.html"
front = "whale-front.html" if WHALE_WATCH else "ridge-front.html"
intro = (Path("site/bevy") / front).read_text()
head = home.read_text().replace("<!-- RIDGE_HOMEPAGE -->", intro)
if WHALE_WATCH:
    # Keep older viewers reachable without labeling the flagship as a Rerun page.
    marker = "<!-- RENDERER_TABS -->"
    head = head.replace(marker, "").replace(
        "<summary>Earlier experiments</summary>",
        '<summary>Earlier experiments</summary>\n'
        '<p><a href="./ridge.html?moment=relay">Across the ridge</a></p>\n' + marker,
    )
    head = head.replace(
        "<title>Shoal | Underwater glider simulation</title>",
        "<title>Before the ship arrives · Shoal</title>",
    ).replace(
        "Ben Racine’s deterministic Rust simulation of underwater gliders sharing plume observations in 32-byte acoustic messages.",
        "A Rust simulation comparing two ways underwater gliders can report suspected right whale calls before a ship arrives.",
    )
home.write_text(head.replace('<details id="earlier-experiments" open>', '<details id="earlier-experiments">'))
page = dist / "ridge.html"
page.write_text(insert_site_header(page.read_text(), site="./", page_id="bevy", bevy=True))
PYTHON
        python3 scripts/write_ridge_evidence.py site/dist/ridge-study.json site/dist/ridge-evidence.json

    fi
    PYTHONPATH=scripts python3 - <<'PYTHON'
from pathlib import Path
from render_docs import insert_site_header

dist = Path("site/dist")
preview = Path("site/bevy/index.html").read_text()
(dist / "bevy-replay.html").write_text(insert_site_header(preview, site="./", page_id="bevy"))
PYTHON
fi

if [ -n "${SHOAL_WHALE_WATCH_DIR:-}" ]; then
    test -s site/dist/ridge.html # Preserve the previously published replay.
    bash scripts/stage_whale_watch.sh site/dist "$SHOAL_WHALE_WATCH_DIR"
fi

PYTHONPATH=scripts python3 - <<'PYTHON'
from pathlib import Path
from fingerprint_replay import apply
from render_docs import renderer_tabs

dist = Path("site/dist")
bevy = (dist / "bevy-replay.html").is_file()
for route, name in (("index.html", "Rerun"), ("reconnect-viewer.html", "JavaScript"), ("bevy-replay.html", "Bevy")):
    page = dist / route
    if page.is_file():
        page.write_text(renderer_tabs(page.read_text(), active=name, bevy=bevy))
apply(dist)
PYTHON

python3 scripts/write_replay_manifest.py site/dist
python3 scripts/check_pages.py site/dist
echo "site ready under site/dist (Rerun $RERUN_VERSION)"
