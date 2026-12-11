"""Describe the exact replay artifacts in a staged Shoal site."""

from __future__ import annotations

import hashlib
import html
import json
import subprocess
import sys
from pathlib import Path

MARKER = "<!-- SHOAL_BUILD_STAMP -->"
RECIPE = "cargo run --release --locked -p shoal-sim --bin reconnect -- --paired-only"


def sha256(path: Path) -> str:
    with path.open("rb") as artifact:
        return hashlib.file_digest(artifact, "sha256").hexdigest()


def write(site: Path, commit: str, dirty: bool = False) -> None:
    """Keep the receipt tied to the bytes that will actually be served."""
    names = ("reconnect-paired.rrd", "reconnect-replay.json")
    receipt = {
        "receipt_version": 1,
        "source_commit": commit,
        "uncommitted_changes": dirty,
        "run": {
            "experiment": "reconnect",
            "seed": 1,
            "gliders": 6,
            "duration_seconds": 3600,
            "frame_budget_bytes": 32,
            "packing_rule": "peer_summary",
            "depth_profile": "glide",
            "loss_patterns": {"partition": "fleet blackout", "independent": "scattered loss"},
            "build_command": RECIPE,
        },
        "files": {
            name: {"sha256": sha256(site / name), "bytes": (site / name).stat().st_size}
            for name in names
        },
    }
    receipt["files"]["reconnect-replay.json"]["schema"] = "shoal-reconnect-v1"
    if commit != "unknown":
        receipt["files"]["reconnect-replay.json"]["schema_documentation"] = (
            f"https://github.com/benracine/shoal/blob/{commit}/spec/SPEC-reconnect-artifact.md"
        )
    home = site / "index.html"
    source = home.read_text()
    if source.count(MARKER) != 1:
        raise ValueError("Expected exactly one replay build stamp")
    (site / "reconnect-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    short = html.escape(commit[:8])
    linked = (
        f'<a href="https://github.com/benracine/shoal/tree/{html.escape(commit, quote=True)}">'
        f'{short}</a>' if commit != "unknown" else "unknown"
    )
    note = ' (local changes)' if dirty else ''
    home.write_text(source.replace(
        MARKER,
        f'<footer class="build-stamp">Site build {linked}{note} · '
        '<a href="./reconnect-receipt.json">Replay receipt</a></footer>',
    ))


if __name__ == "__main__":
    rev = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=False)
    status = subprocess.run(["git", "status", "--porcelain"], capture_output=True, text=True, check=False)
    write(Path(sys.argv[1]), rev.stdout.strip() if rev.returncode == 0 else "unknown", bool(status.stdout))
