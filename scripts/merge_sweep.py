#!/usr/bin/env python3
"""Assemble a complete per-run sweep CSV from seed shards."""

import argparse
import csv
from itertools import product
from pathlib import Path

STRATEGIES = ("round_robin", "freshest_first", "value_per_byte")
LOSSES = ("0.000", "0.100", "0.300", "0.500")


def merge(parts: list[Path], target: Path, seeds: int) -> None:
    columns = None
    cells = {}
    expected = list(product(range(1, seeds + 1), LOSSES, STRATEGIES))
    for part in parts:
        with part.open(newline="") as file:
            rows = csv.DictReader(file)
            if columns is None:
                columns = rows.fieldnames
            if rows.fieldnames != columns or not columns:
                raise ValueError(f"{part}: inconsistent or missing CSV header")
            for row in rows:
                key = (int(row["seed"]), row["loss"], row["strategy"])
                if key in cells:
                    raise ValueError(f"{part}: duplicate cell {key}")
                cells[key] = row
    missing = set(expected) - cells.keys()
    extra = cells.keys() - set(expected)
    if missing or extra:
        raise ValueError(f"expected {len(expected)} cells; {len(missing)} missing, {len(extra)} extra")
    assert columns is not None
    target.parent.mkdir(parents=True, exist_ok=True)
    with target.open("w", newline="") as file:
        writer = csv.DictWriter(file, columns, lineterminator="\n")
        writer.writeheader()
        writer.writerows(cells[key] for key in expected)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", type=Path)
    parser.add_argument("parts", nargs="+", type=Path)
    parser.add_argument("--seeds", type=int, default=100)
    args = parser.parse_args()
    if args.seeds < 1:
        parser.error("--seeds must be positive")
    merge(args.parts, args.target, args.seeds)
