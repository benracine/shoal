#!/usr/bin/env bash
# Add a whale-watch preview to an existing Pages candidate without switching its homepage.
set -euo pipefail
cd "$(dirname "$0")/.."
dist="${1:?usage: stage_whale_watch.sh PAGES_DIR RECORDINGS_DIR}"
recordings="${2:?pass a directory containing whale-recording.json and whale-watch.rrd}"
test -f "$dist/index.html"
test -s "$dist/bevy-runtime/shoal_bevy_preview_bg.wasm"
test -s "$recordings/whale-watch.rrd"
python3 scripts/check_whale_recording.py "$recordings/whale-recording.json" > "$dist/whale-evidence.json"
cp site/bevy/whale-preview.{css,mjs} site/bevy/whale-{network,timeline,rerun}.mjs "$dist/"
cp "$recordings/whale-recording.json" "$recordings/whale-watch.rrd" "$dist/"
PYTHONPATH=scripts python3 - "$dist" <<'PY'
import sys
from pathlib import Path
from render_docs import insert_site_header

page = Path("site/bevy/whale-preview.html").read_text()
target = Path(sys.argv[1]) / "whale-watch.html"
page = page.replace(
    '<link rel="stylesheet" href="./whale-preview.css">',
    '<link rel="stylesheet" href="./style.css">\n'
    '<link rel="stylesheet" href="./navigation.css">\n'
    '<link rel="stylesheet" href="./whale-preview.css">',
)
target.write_text(insert_site_header(page, site="./", page_id="bevy", bevy=True))
PY
