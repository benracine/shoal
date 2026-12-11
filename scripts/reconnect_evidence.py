#!/usr/bin/env python3
"""Calculate coverage, error tails and link counts from the reconnect showcase."""

import argparse
import csv
import json
from math import hypot
from pathlib import Path
from statistics import median, quantiles

SLOT_S = 10
RETURN_S = 40 * 60
MOVE_S = 20 * 60
RECOVERY_M = 1500
BINS = ((18 * 60, 20 * 60), (20 * 60, 22 * 60), (38 * 60, 40 * 60), (40 * 60, 42 * 60))


def contact_counts(path: Path) -> list[tuple[int, int]]:
    """Pairs of eligible and delivered cross-group receptions per send-time bin."""
    counts = [[0, 0] for _ in BINS]
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            cross = (int(row["from"]) < 3) != (int(row["to"]) < 3)
            if not cross or row["outcome"] == "out_of_range":
                continue
            sent_s = int(row["sent_ms"]) // 1000
            for (start, end), pair in zip(BINS, counts, strict=True):
                if start <= sent_s < end:
                    pair[0] += 1
                    pair[1] += row["outcome"] == "delivered"
    return [tuple(pair) for pair in counts]


def location_scores(frames: list, first_s: int, final_s: int) -> dict[str, float | None]:
    """Score each recorded interval, excluding the end-of-window sample."""
    errors = []
    filled = []
    missing_s = 0
    beyond_s = 0
    window = frames[first_s // SLOT_S : final_s // SLOT_S]
    for true_x, true_y, vehicles, _ in window:
        frame_errors = [
            hypot(x - true_x, y - true_y)
            for _, _, _, x, y in vehicles[:3]
            if x is not None and y is not None
        ]
        errors.extend(frame_errors)
        filled.extend(frame_errors)
        filled.extend([hypot(5000 - true_x, 5000 - true_y)] * (3 - len(frame_errors)))
        if len(frame_errors) < 2:
            missing_s += SLOT_S
        elif sum(e <= RECOVERY_M for e in frame_errors) < 2:
            beyond_s += SLOT_S
    return {
        "coverage": len(errors) / len(filled),
        "available_median_m": median(errors) if errors else None,
        "available_p90_m": quantiles(errors, n=10, method="inclusive")[-1] if len(errors) > 1 else None,
        "center_fallback_median_m": median(filled),
        "group_above_threshold_s": beyond_s,
        "group_unavailable_s": missing_s,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("replay", type=Path, help="site/reconnect-replay.json")
    parser.add_argument("--contacts", type=Path, help="output/reconnect directory")
    args = parser.parse_args()
    replay = json.loads(args.replay.read_text())
    for name, mode in replay.items():
        print(name)
        if args.contacts is not None:
            for (start, end), (eligible, delivered) in zip(BINS, contact_counts(args.contacts / name / "contacts.csv"), strict=True):
                print(f"  {start // 60:02d}:00–{end // 60:02d}:00: {delivered}/{eligible} delivered/eligible")
        for first_s, final_s in ((0, 3600), (MOVE_S, RETURN_S), (RETURN_S, 42 * 60)):
            scores = location_scores(mode["frames"], first_s, final_s)
            print(f"  {first_s // 60:02d}:00–{final_s // 60:02d}:00: {json.dumps(scores)}")
