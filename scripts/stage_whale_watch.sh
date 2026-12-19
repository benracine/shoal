#!/usr/bin/env bash
# Stage the standalone whale replay and, on cutover, the same replay on the homepage.
set -euo pipefail
cd "$(dirname "$0")/.."
dist="${1:?usage: stage_whale_watch.sh PAGES_DIR RECORDINGS_DIR}"
recordings="${2:?pass a directory containing whale-recording.json and whale-watch.rrd}"
test -f "$dist/index.html"
test -s "$dist/bevy-runtime/shoal_bevy_preview_bg.wasm"
for name in whale-watch.rrd whale-watch-clear.rrd whale-watch-partition.rrd; do
  test -s "$recordings/$name"
  cp "$recordings/$name" "$dist/"
done
python3 scripts/check_whale_recording.py "$recordings/whale-recording.json" > "$dist/whale-evidence.json"
cp site/bevy/whale-preview.{css,mjs} site/bevy/whale-{network,timeline,rerun}.mjs "$dist/"
cp "$recordings/whale-recording.json" "$dist/"
PYTHONPATH=scripts python3 - "$dist" <<'PY'
import sys
from pathlib import Path
from render_docs import WHALE_WATCH, insert_site_header

page = Path("site/bevy/whale-preview.html").read_text()
target = Path(sys.argv[1]) / "whale-watch.html"
page = page.replace(
    '<link rel="stylesheet" href="./whale-preview.css">',
    '<link rel="stylesheet" href="./style.css">\n'
    '<link rel="stylesheet" href="./navigation.css">\n'
    '<link rel="stylesheet" href="./whale-preview.css">',
)
target.write_text(insert_site_header(page, site="./", page_id="whale-watch", bevy=True))
if WHALE_WATCH:
    home = target.with_name("index.html")
    markup = home.read_text()
    start = markup.index('<section class="replay-guide page-turn-copy" aria-labelledby="whale-front-title">')
    stop = markup.index("</section>", start) + len("</section>")
    replay = page.split('<main class="whale-watch" data-page-turn>', 1)[1].split("</main>", 1)[0]
    replay = replay.replace("<!-- SHARED_SITE_PAGER -->", "")
    scripts = page.split("</main>", 1)[1].split("</body>", 1)[0]
    scripts = scripts.replace('<script src="./docs-keys.js" defer></script>', "")
    markup = markup[:start] + '<section class="whale-watch" aria-labelledby="whale-front-title">' + replay + "</section>" + markup[stop:]
    markup = markup.replace("</head>", '<link rel="stylesheet" href="./whale-preview.css">\n</head>')
    home.write_text(markup.replace("</body>", scripts + "</body>"))
PY
