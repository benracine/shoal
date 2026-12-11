#!/usr/bin/env python3
"""Summarize matched-seed plume-error differences from the Rust sweep CSV."""

import argparse
import csv
from collections import defaultdict
from math import isfinite
from pathlib import Path
from statistics import median, quantiles


def read_scores(path: Path, selected_loss: float | None = None) -> dict[float, dict[str, dict[int, float]]]:
    scores = defaultdict(lambda: defaultdict(dict))
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            loss = float(row["loss"])
            if selected_loss is not None and loss != selected_loss:
                continue
            seed = int(row["seed"])
            error = float(row["median_error_m"])
            series = scores[loss][row["strategy"]]
            if seed in series or not isfinite(error) or error < 0:
                raise ValueError(f"{path}: invalid or duplicate score at loss {loss}, seed {seed}")
            series[seed] = error
    if not scores:
        condition = f" at {selected_loss:.0%} configured loss" if selected_loss is not None else ""
        raise ValueError(f"{path}: no sweep scores{condition}")
    return scores


def paired_scores(left: dict[int, float], right: dict[int, float]) -> str:
    """A positive difference and a win both mean the left strategy scores lower."""
    if left.keys() != right.keys() or len(left) < 2:
        raise ValueError("comparison needs matching sets of at least two seeds")
    differences = [right[seed] - score for seed, score in left.items()]
    q1, _, q3 = quantiles(differences, n=4, method="inclusive")
    wins = sum(value > 0 for value in differences)
    ties = sum(value == 0 for value in differences)
    losses = len(differences) - wins - ties
    return f"{median(differences):+.0f} m | {q1:+.0f} to {q3:+.0f} m | {wins} / {ties} / {losses}"


def report(path: Path, no_boost_path: Path | None, selected_loss: float | None) -> None:
    scores = read_scores(path, selected_loss)
    no_boost = read_scores(no_boost_path, selected_loss) if no_boost_path else None
    if no_boost is not None and scores.keys() != no_boost.keys():
        raise ValueError("boosted and unboosted runs used different loss settings")
    if no_boost is not None:
        for loss, series in scores.items():
            controls = ("freshest_first", "round_robin")
            if any(series[key] != no_boost[loss][key] for key in controls):
                raise ValueError(f"control scores changed at loss {loss}; check that only the boost changed")

    print("Configured loss | Median difference | Middle half | Wins / ties / losses")
    for loss, series in sorted(scores.items()):
        value = series["value_per_byte"]
        comparator = series["freshest_first"] if no_boost is None else no_boost[loss]["value_per_byte"]
        print(f"{loss:.0%} | {paired_scores(value, comparator)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sweep", type=Path)
    parser.add_argument("--loss", type=float, help="report one loss setting as a fraction (for example, 0.30)")
    parser.add_argument("--no-boost", type=Path, help="second sweep with only the detection multiplier set to 1.0")
    args = parser.parse_args()
    report(args.sweep, args.no_boost, args.loss)
