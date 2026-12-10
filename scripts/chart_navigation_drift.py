"""Draw the last sample of two navigation-drift runs on identical axes."""

from __future__ import annotations

import csv
import math
import sys
from pathlib import Path
from statistics import mean

PANELS = (("perfect", "Perfect position"), ("launch_only", "Launch fix only"))
HALF_SPAN_KM = 2.0
SIZE = 258
START_Y = 63


def last_samples(source: Path) -> dict[str, list[dict[str, str]]]:
    """Read only the final tick in each selected run."""
    samples: dict[str, list[dict[str, str]]] = {key: [] for key, _ in PANELS}
    latest = dict.fromkeys(samples, -1)
    with source.open(newline="") as f:
        for row in csv.DictReader(f):
            key = row["navigation"]
            if key not in samples:
                continue
            t = int(row["seconds"])
            if t > latest[key]:
                samples[key] = []
                latest[key] = t
            if t == latest[key]:
                samples[key].append(row)
    if any(len(rows) != 3 for rows in samples.values()) or len(set(latest.values())) != 1:
        raise ValueError("expected three gliders at the same final tick in both runs")
    return samples


def panel(rows: list[dict[str, str]], label: str, left: int) -> str:
    origin = (float(rows[0]["true_plume_east_m"]), float(rows[0]["true_plume_north_m"]))
    offsets = [
        ((float(row["estimated_plume_east_m"]) - origin[0]) / 1000,
         (float(row["estimated_plume_north_m"]) - origin[1]) / 1000)
        for row in rows
    ]
    if not all(math.isfinite(v) and abs(v) <= HALF_SPAN_KM for p in offsets for v in p):
        raise ValueError("estimate falls outside the figure bounds")
    center_x, center_y = left + SIZE / 2, START_Y + SIZE / 2
    scale = SIZE / (2 * HALF_SPAN_KM)
    points = [(center_x + x * scale, center_y - y * scale) for x, y in offsets]
    err_km = mean(float(row["plume_error_m"]) for row in rows) / 1000
    spread_m = float(rows[0]["disagreement_m"])
    grid = "".join(
        f'<path d="M{left},{START_Y + i * scale:.2f}h{SIZE} M{left + i * scale:.2f},{START_Y}v{SIZE}"/>'
        for i in range(5)
    )
    dots = "".join(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="3.2"/>' for x, y in points)
    avg_x, avg_y = (mean(p[i] for p in points) for i in (0, 1))
    return f"""
<text class="heading" x="{left}" y="25">{label}</text>
<text class="detail" x="{left}" y="47">Mean error {err_km:.2f} km · Spread {spread_m:.0f} m</text>
<rect x="{left}" y="{START_Y}" width="{SIZE}" height="{SIZE}" fill="#10222c"/>
<g stroke="#294451" stroke-width="1">{grid}</g>
<path d="M{center_x},{center_y}L{avg_x:.2f},{avg_y:.2f}" stroke="#ffbb80" stroke-width="1.5" stroke-dasharray="4 4"/>
<circle cx="{center_x}" cy="{center_y}" r="5.5" fill="none" stroke="#9cedba" stroke-width="2"/>
<g fill="#ffbb80">{dots}</g>
<text class="detail" x="{left}" y="341">← west · 4 km across · east →</text>
"""


def main() -> None:
    source, dest = map(Path, sys.argv[1:])
    samples = last_samples(source)
    panels = "".join(panel(samples[key], label, left)
                     for (key, label), left in zip(PANELS, (18, 303), strict=True))
    dest.write_text(f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 579 386" role="img"
 aria-labelledby="title description">
<title id="title">Agreement and accuracy after three hours</title>
<desc id="description">Two maps on the same scale show the three glider estimates and true center.</desc>
<style>
text {{ font-family: system-ui, sans-serif; fill: #e5eff4; }}
.heading {{ font-size: 17px; font-weight: 700; }}
.detail {{ font-size: 13px; fill: #c2d5de; }}
</style>
<rect width="579" height="386" rx="12" fill="#0b1922"/>
{panels}
<circle cx="24" cy="364" r="5" fill="none" stroke="#9cedba" stroke-width="2"/>
<text class="detail" x="36" y="369">True plume center</text>
<circle cx="189" cy="364" r="4" fill="#ffbb80"/>
<text class="detail" x="201" y="369">Glider estimates</text>
</svg>
""")


if __name__ == "__main__":
    main()
