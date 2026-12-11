#!/usr/bin/env python3
"""Rescore the published reconnect replay under several recovery thresholds."""

import argparse
import json
from math import hypot
from pathlib import Path

RETURN_S = 40 * 60
SLOT_S = 10
FRAME_COUNT = 60 * 60 // SLOT_S + 1


def recovery(frames: list, max_error_m: float, samples: int) -> int | None:
    """Return seconds to sustained recovery, or None if the pair never recovers."""
    streak = 0
    for elapsed_slots, (true_x, true_y, vehicles, _) in enumerate(frames[RETURN_S // SLOT_S :]):
        close = sum(
            x is not None and y is not None and hypot(x - true_x, y - true_y) <= max_error_m
            for _, _, _, x, y in vehicles[:3]
        )
        streak = streak + 1 if close >= 2 else 0
        if streak == samples:
            return (elapsed_slots - (samples - 1)) * SLOT_S
    return None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("replay", type=Path, help="the site/reconnect-replay.json recording")
    args = parser.parse_args()
    replay = json.loads(args.replay.read_text())
    modes = [replay[name] for name in ("partition", "independent")]
    if any(len(mode["frames"]) != FRAME_COUNT for mode in modes):
        raise ValueError("expected one frame every ten seconds through minute 60")
    if any(recovery(mode["frames"], 1500, 3) != mode["recovery_s"] for mode in modes):
        raise ValueError("recomputed default score disagrees with the recorded score")
    print("Distance | Consecutive samples | Blackout | Scattered loss")
    for distance_m, samples in ((1000, 3), (1500, 3), (2000, 3), (1500, 1), (1500, 5)):
        scores = [recovery(mode["frames"], distance_m, samples) for mode in modes]
        cells = [f"{score} s" if score is not None else "Did not recover" for score in scores]
        print(f"{distance_m:,} m | {samples} | {' | '.join(cells)}")
