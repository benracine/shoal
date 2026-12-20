#!/usr/bin/env python3
"""Check the review baseline or the experiment artifacts from a Pages release."""
import argparse
import json
from pathlib import Path
import subprocess

from check_whale_recording import audit, require

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "spec" / "whale-expected.json"


def result(evidence):
    return {key: evidence[key] for key in ("deadline_s", "review_ready_s")}


def compare(actual, expected):
    require(result(actual) == result(expected),
            f"Whale-watch result changed: expected {result(expected)}, got {result(actual)}")


def check_release(local, hosted, receipt, revision):
    require(receipt["build"]["commit"] == revision,
            "Pages and this checkout are different commits")
    require(receipt["recording"]["sha256"] == hosted["sha256"],
            "Hosted ledger does not match the Pages receipt")
    compare(local, hosted)


def clock(seconds):
    return "Never" if seconds is None else f"{seconds // 60:02}:{seconds % 60:02}"


def print_summary(evidence):
    print(f"Evidence ready at shore (deadline {clock(evidence['deadline_s'])})")
    print(f"{'Link condition':24} {'Direct only':>11} {'Peer relay':>11}")
    for case, label in (("ridge_window", "Ridge shadow"), ("clear", "Clear direct contact"),
                        ("partition", "Complete partition")):
        row = evidence["review_ready_s"][case]
        print(f"{label:24} {clock(row['star']):>11} {clock(row['relay']):>11}")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("evidence", type=Path, help="Local audit JSON from the whale launcher")
    cli.add_argument("--release", nargs=2, type=Path, metavar=("RECEIPT", "LEDGER"))
    args = cli.parse_args()
    try:
        local = json.loads(args.evidence.read_text(encoding="utf-8"))
        compare(local, json.loads(BASELINE.read_text(encoding="utf-8")))
        if args.release:
            receipt, ledger = args.release
            revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT,
                                               text=True).strip()
            check_release(local, audit(ledger), json.loads(receipt.read_text(encoding="utf-8")),
                          revision)
    except (KeyError, OSError, ValueError, subprocess.CalledProcessError) as error:
        cli.exit(1, f"{error}\n")
    print_summary(local)
    if args.release:
        print("Matches the published result.")


if __name__ == "__main__":
    main()
