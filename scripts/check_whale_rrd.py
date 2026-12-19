"""Cross-check the paired Rerun series against the independently audited ledger.

Run with the repository's pinned Rerun CLI available on PATH.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
from pathlib import Path

ROW = re.compile(r"PT(\d+)S\s*┆\s*\[([0-3]\.0)\]")
CASES = {"ridge_window": "ridge", "clear": "clear", "partition": "partition"}
LABELS = {"ridge_window": "Ridge shadow", "clear": "Clear direct contact", "partition": "Complete partition"}


def check(runner: str, recording: Path, ledger: Path, case: str, *, legacy: bool = False) -> None:
    subprocess.run([runner, "rrd", "verify", str(recording)], check=True)
    if not legacy:
        metadata = subprocess.check_output(
            [runner, "rrd", "print", "-vvv", "--entity", "/watch/case", str(recording)],
            text=True,
        )
        if LABELS[case] not in metadata:
            raise ValueError(f"{recording}: wrong 3D case, expected {LABELS[case]}")
    model = json.loads(ledger.read_text())
    for run in model["runs"]:
        entity = f"/{CASES[run['case']]}/calls/{run['policy']}"
        report = subprocess.check_output(
            [runner, "rrd", "print", "-vvv", "--entity", entity, str(recording)],
            text=True,
        )
        rows = [(int(sec), int(float(value))) for sec, value in ROW.findall(report)]
        if not rows:
            raise ValueError(f"{entity}: missing decoded samples")
        ready = next((sec for sec, value in rows if value == 3), None)
        if ready != run["ready_s"]:
            raise ValueError(f"{entity}: Rerun has {ready}, ledger has {run['ready_s']}")
        print(f"{entity}: ready at {ready if ready is not None else 'never'}")
        if run["case"] == case:
            scene = f"/scene/{run['policy']}/delivered"
            geometry = subprocess.check_output(
                [runner, "rrd", "print", "-v", "--entity", scene, str(recording)],
                text=True,
            )
            drawn = sum(map(int, re.findall(r"with (\d+) rows?[^\n]*@Arrows3D:vectors", geometry)))
            expected = sum(event["kind"] == "sent" and bool(event["to"]) for event in run["events"])
            if drawn != expected:
                raise ValueError(f"{scene}: Rerun has {drawn} arrow batches, expected {expected}")
    captions = subprocess.check_output(
        [runner, "rrd", "print", "-vvv", "--entity", "/watch/story", str(recording)], text=True,
    )
    deadline = model["deadline_s"]
    if not re.search(rf"PT{deadline}S[^\n]*The ship enters the watch area", captions):
        raise ValueError("Rerun is missing the caption at the modeled ship deadline")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("recording", type=Path)
    parser.add_argument("ledger", type=Path)
    parser.add_argument("--rerun", default="rerun")
    parser.add_argument("--case", choices=CASES)
    options = parser.parse_args()
    check(options.rerun, options.recording, options.ledger,
          options.case or "ridge_window", legacy=options.case is None)
