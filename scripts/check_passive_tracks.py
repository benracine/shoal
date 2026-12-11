"""Independently check paired CSV columns using exact solid-body rotation."""
import csv
import math
import statistics
import sys
from pathlib import Path

samples = list(csv.DictReader(Path(sys.argv[1]).open()))
assert len(samples) == 182
max_error = 0.0
for row in samples:
    sec = int(row["seconds"])
    expected = [0.0, 0.0]
    px, py = float(row["x_m"]), float(row["y_m"])
    assert px == 5750 + 0.3 * (sec if row["track"] == "eastbound" else 5400 - sec)
    assert py == 4900
    for release in range(0, sec + 1, 60):
        old = release < 1800
        dx, dy = (6000 if old else 6750) - 5000, -100
        age = sec - release
        # Both source radii are below the peak-current radius (3000 m).
        omega = 0.2 / 3000
        c, s = math.cos(omega * age), math.sin(omega * age)
        cx, cy = 5000 + c * dx - s * dy, 5000 + s * dx + c * dy
        variance = 150**2 + 2 * 5 * age
        squared = (px - cx)**2 + (py - cy)**2
        concentration = 6e6 / (2 * math.pi * variance) * math.exp(-squared / (2 * variance))
        expected[not old] += concentration
    for measured, value in zip(("old_mg_m2", "new_mg_m2"), expected):
        max_error = max(max_error, abs(float(row[measured]) - value))
    if sec < 1800:
        assert row["retained_mg_m2"] == row["reset_mg_m2"]
    else:
        assert row["new_mg_m2"] == row["reset_mg_m2"]

assert max_error < 0.05, max_error
print(f"182 matched-position samples; maximum distance from independent analytic density: {max_error:.5f} mg/m²")
for track in ("eastbound", "westbound"):
    rows = [r for r in samples if r["track"] == track and int(r["seconds"]) >= 1800]
    xs = [float(r["old_mg_m2"]) for r in rows]
    peak = rows[xs.index(max(xs))]
    print(f"{track}: mean excess {statistics.mean(xs):.2f} mg/m²; peak {max(xs):.2f} at {int(peak['seconds']) // 60:02d}:00")
    for t in (1800, 2400, 3600):
        r = next(r for r in rows if int(r["seconds"]) == t)
        print(f"  {t // 60:02d}:00 x={r['x_m']} m, retained {float(r['retained_mg_m2']):.2f}, reset {float(r['reset_mg_m2']):.2f}, carryover {float(r['old_mg_m2']):.2f} mg/m²")
