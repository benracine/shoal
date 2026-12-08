"""Serves a recording with CORS so the hosted Rerun web viewer can load it.

Opens the matching app.rerun.io viewer against a local HTTP URL. The curated
file lives under output/; GitHub Pages cannot use this app.rerun.io pattern
because Pages sends no Access-Control-Allow-Origin header.
"""

import http.server
import sys
import webbrowser
from functools import partial
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PORT = 8765


class CorsHandler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()


def main():
    rerun_version, rrd = sys.argv[1], sys.argv[2]
    path = Path(rrd)
    if not path.is_absolute():
        path = ROOT / path
    if not path.is_file():
        raise SystemExit(f"missing recording: {path}")
    rel = path.resolve().relative_to(ROOT.resolve()).as_posix()
    url = (
        f"https://app.rerun.io/version/{rerun_version}/"
        f"?url=http://127.0.0.1:{PORT}/{rel}"
    )
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", PORT), partial(CorsHandler, directory=str(ROOT))
    )
    print(f"viewer: {url}\nCtrl-C to stop")
    webbrowser.open(url)
    server.serve_forever()


if __name__ == "__main__":
    main()
