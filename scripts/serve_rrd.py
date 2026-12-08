"""Serves the repo root with CORS so the hosted Rerun web viewer can load
local .rrd files, then opens the viewer on the given recording."""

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
    url = f"https://app.rerun.io/version/{rerun_version}/?url=http://127.0.0.1:{PORT}/{rrd}"
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", PORT), partial(CorsHandler, directory=str(ROOT))
    )
    print(f"viewer: {url}\nCtrl-C to stop")
    webbrowser.open(url)
    server.serve_forever()


if __name__ == "__main__":
    main()
