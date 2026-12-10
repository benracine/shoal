"""Make a browser data file from the paired, local reconnect recordings."""

import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUNS = ROOT / "output" / "reconnect"


def rows(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream))


def panel(mode, recovery_s):
    root = RUNS / mode
    frames = {}
    for row in rows(root / "estimates.csv"):
        time = int(row["time_ms"]) // 1_000
        frame = frames.setdefault(
            time, [float(row["true_x"]), float(row["true_y"]), [], []]
        )
        frame[2].append([
            float(row["position_x"]),
            float(row["position_y"]),
            float(row["depth_m"]),
            float(row["estimate_x"]) if row["estimate_x"] else None,
            float(row["estimate_y"]) if row["estimate_y"] else None,
        ])
    for row in rows(root / "contacts.csv"):
        time = int(row["sent_ms"]) // 1_000
        a, b = int(row["from"]), int(row["to"])
        if (a < 3) != (b < 3):
            frames[time][3].append(
                [a, b, int(row["outcome"] == "delivered"), int(row["new_observations"])]
            )
    return {"frames": list(frames.values()), "recovery_s": recovery_s}


def main():
    scores = {
        row["loss"]: int(row["recovery_s"]) if row["recovery_s"] else None
        for row in rows(RUNS / "comparison.csv")
        if row["seed"] == "1"
        and row["depth"] == "cycle"
        and row["policy"] == "peer_summary"
    }
    data = {mode: panel(mode, scores[mode]) for mode in ("partition", "independent")}
    if not all(len(run["frames"]) == 361 for run in data.values()):
        raise ValueError("each recording must contain 361 timed samples")
    (ROOT / "site" / "reconnect-replay.json").write_text(
        json.dumps(data, separators=(",", ":")) + "\n"
    )


if __name__ == "__main__":
    main()
