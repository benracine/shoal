"""Use one release fingerprint for the replay pages and their interdependent assets."""

from __future__ import annotations

import hashlib
from pathlib import Path

COMMON = ("style.css", "navigation.css", "docs-keys.js", "viewer-links.js")
REPLAY = (
    "main.js", "reconnect-controls.js", "reconnect-controls.css",
    "reconnect-viewer.js", "replay-scores.js", "reconnect-replay.json", "reconnect-40m.webp",
)
BEVY = ("bevy-preview.js", "bevy-preview.css")
PAGES = ("index.html", "reconnect-viewer.html", "bevy-replay.html")


def apply(dist: Path) -> None:
    files = (*COMMON, *REPLAY, *(BEVY if (dist / "bevy-replay.html").is_file() else ()))
    payloads = {name: (dist / name).read_bytes() for name in files}
    signature = hashlib.sha256()
    for name, payload in payloads.items():
        signature.update(name.encode() + b"\0" + hashlib.sha256(payload).digest())
    token = signature.hexdigest()[:16]
    names = {name: f"{Path(name).stem}-{token}{Path(name).suffix}" for name in files}

    def linked(source: bytes) -> bytes:
        for old, new in names.items():
            for quote in ("'", '"'):
                source = source.replace(f"./{old}{quote}".encode(), f"./{new}{quote}".encode())
        return source

    for name, payload in payloads.items():
        (dist / names[name]).write_bytes(linked(payload) if name.endswith(".js") else payload)

    for name in PAGES:
        path = dist / name
        if path.is_file():
            path.write_bytes(linked(path.read_bytes()))
