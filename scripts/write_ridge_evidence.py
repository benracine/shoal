#!/usr/bin/env python3
"""Describe the exact ridge recording tested and packaged by the CI build."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def main() -> None:
    """Emit evidence only after the build has successfully run the named checks."""
    if os.environ.get("SHOAL_RIDGE_TESTS_VERIFIED") != "1":
        return
    recording, out = map(Path, sys.argv[1:])
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    repo, run, expected = (os.environ[name] for name in ("GITHUB_REPOSITORY", "GITHUB_RUN_ID", "GITHUB_SHA"))
    if source != expected:
        raise SystemExit("ridge evidence commit does not match the build checkout")
    payload = recording.read_bytes()
    results = {
        "source_commit": source,
        "source_url": f"https://github.com/{repo}/commit/{source}",
        "build_url": f"https://github.com/{repo}/actions/runs/{run}",
        "recording": {
            "path": "ridge-study.json",
            "bytes": len(payload),
            "sha256": hashlib.sha256(payload).hexdigest(),
        },
        "checks_passed_before_packaging": [
            "cargo test --locked -p shoal-sim --example ridge",
            "cargo test --locked --manifest-path site/bevy/Cargo.toml",
            "cargo build --locked --manifest-path site/bevy/Cargo.toml --target wasm32-unknown-unknown --release",
        ],
    }
    out.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
