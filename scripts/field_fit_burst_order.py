#!/usr/bin/env python3
"""Compare sea-trial-fitted synthetic loss with the same outcomes shuffled."""

import argparse
import csv
from dataclasses import dataclass
import random
from statistics import median
import sys


# Chitre and Chua (2014), Fig. 6, link 21→28, segment §5, per second.
ENTER_LOSS = 0.005
LEAVE_LOSS = 0.044
STATIONARY_LOSS = ENTER_LOSS / (ENTER_LOSS + LEAVE_LOSS)


def drop_probability(previous_drop: bool, seconds: int) -> float:
    """Probability of loss at the next opportunity; equation (5), loss column."""
    persistence = (1 - ENTER_LOSS - LEAVE_LOSS) ** seconds
    return STATIONARY_LOSS + (int(previous_drop) - STATIONARY_LOSS) * persistence


def ordered_drops(seed: int, attempts: int, interval_s: int) -> list[bool]:
    rng = random.Random(seed)
    drop = rng.random() < STATIONARY_LOSS
    outcomes = []
    for _ in range(attempts):
        drop = rng.random() < drop_probability(drop, interval_s)
        outcomes.append(drop)
    return outcomes


def shuffled_drops(outcomes: list[bool], seed: int) -> list[bool]:
    shuffled = outcomes.copy()
    random.Random(f"field-fit-control:{seed}").shuffle(shuffled)
    return shuffled


@dataclass(frozen=True)
class Metrics:
    losses: int
    longest_run: int
    mean_age_s: float
    max_age_s: int


def summarize(outcomes: list[bool], interval_s: int) -> Metrics:
    streak = longest = age_sum = 0
    for drop in outcomes:
        streak = streak + 1 if drop else 0
        longest = max(longest, streak)
        age_sum += streak * interval_s
    return Metrics(sum(outcomes), longest, age_sum / len(outcomes), longest * interval_s)


def trial(seed: int, attempts: int, interval_s: int) -> tuple[Metrics, Metrics]:
    ordered = ordered_drops(seed, attempts, interval_s)
    return summarize(ordered, interval_s), summarize(shuffled_drops(ordered, seed), interval_s)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", action="store_true", help="write one row per seed and order")
    args = parser.parse_args()
    interval_s = 5
    attempts = 3600 // interval_s
    result = [trial(seed, attempts, interval_s) for seed in range(32)]
    labels = ("field-fit ordered", "equal-count shuffled")
    if args.csv:
        writer = csv.writer(sys.stdout, lineterminator="\n")
        writer.writerow(("seed", "ordering", "attempts", "interval_s", "losses",
                         "longest_loss_run", "mean_age_s", "max_age_s"))
        for seed, pair in enumerate(result):
            for label, score in zip(labels, pair, strict=True):
                writer.writerow((seed, label, attempts, interval_s, score.losses,
                                 score.longest_run, f"{score.mean_age_s:.3f}", score.max_age_s))
    else:
        print("Simulated outcomes, not field logs: MISSION 2013 fit (§5, link 21→28)")
        print(f"{len(result)} paired seeds · {attempts} attempts per seed · {interval_s} s apart")
        for label, series in zip(labels, zip(*result, strict=True), strict=True):
            print(
                f"{label}: median {median(m.losses for m in series):g} losses; "
                f"{median(m.longest_run for m in series):g} longest run; "
                f"{median(m.mean_age_s for m in series):.2f} s mean age; "
                f"{median(m.max_age_s for m in series):g} s max age"
            )


if __name__ == "__main__":
    main()
