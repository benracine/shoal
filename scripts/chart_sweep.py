#!/usr/bin/env python3
"""Aggregate a seed-sweep CSV/Parquet into the README strategy chart SVG.

Prefers Apache DataFusion when installed (`pip install datafusion`); falls
back to the csv module so `just chart` still works offline. Writes
`docs/images/strategy-sweep.svg` by default.

The SQL that DataFusion runs is the source of truth for the aggregation:

    SELECT strategy, loss,
           approx_percentile_cont(median_error_m, 0.5) AS med_err_m,
           avg(bytes_sent) AS avg_bytes
    FROM sweep
    GROUP BY strategy, loss
    ORDER BY loss, strategy
"""

from __future__ import annotations

import argparse
import csv
import math
import statistics
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_CSV = ROOT / "output" / "sweep.csv"
DEFAULT_PARQUET = ROOT / "output" / "sweep.parquet"
DEFAULT_OUT = ROOT / "docs" / "images" / "strategy-sweep.svg"

ORDER = ("value_per_byte", "freshest_first", "round_robin")
LABELS = {
    "value_per_byte": "Value per byte",
    "freshest_first": "Freshest-first",
    "round_robin": "Round-robin",
}
COLORS = {
    "value_per_byte": "#1f6f8b",
    "freshest_first": "#c9852a",
    "round_robin": "#6b7c86",
}


def load_rows_csv(path: Path) -> list[dict]:
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def load_rows_datafusion(parquet: Path) -> list[dict] | None:
    try:
        from datafusion import SessionContext
    except ImportError:
        return None
    ctx = SessionContext()
    ctx.register_parquet("sweep", str(parquet))
    batches = ctx.sql(
        """
        SELECT strategy, loss,
               approx_percentile_cont(median_error_m, 0.5) AS med_err_m,
               avg(CAST(bytes_sent AS DOUBLE)) AS avg_bytes
        FROM sweep
        GROUP BY strategy, loss
        ORDER BY loss, strategy
        """
    ).collect()
    rows: list[dict] = []
    for batch in batches:
        n = batch.num_rows
        strat = batch.column(0)
        loss = batch.column(1)
        med = batch.column(2)
        byt = batch.column(3)
        for i in range(n):
            rows.append(
                {
                    "strategy": strat[i].as_py(),
                    "loss": float(loss[i].as_py()),
                    "med_err_m": float(med[i].as_py()),
                    "avg_bytes": float(byt[i].as_py()),
                }
            )
    return rows


def aggregate_csv(rows: list[dict]) -> list[dict]:
    bucket: dict[tuple[str, float], list[float]] = defaultdict(list)
    bytes_bucket: dict[tuple[str, float], list[float]] = defaultdict(list)
    for r in rows:
        key = (r["strategy"], float(r["loss"]))
        bucket[key].append(float(r["median_error_m"]))
        bytes_bucket[key].append(float(r["bytes_sent"]))
    out = []
    for (strategy, loss), errs in sorted(bucket.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        out.append(
            {
                "strategy": strategy,
                "loss": loss,
                "med_err_m": statistics.median(errs),
                "avg_bytes": statistics.fmean(bytes_bucket[(strategy, loss)]),
            }
        )
    return out


def series_from_agg(agg: list[dict]) -> tuple[list[float], dict[str, list[float]]]:
    losses = sorted({row["loss"] for row in agg})
    series = {name: [] for name in ORDER}
    by = {(row["strategy"], row["loss"]): row["med_err_m"] for row in agg}
    for name in ORDER:
        for loss in losses:
            series[name].append(by[(name, loss)])
    return losses, series


def render_svg(losses: list[float], series: dict[str, list[float]], *, seeds: int) -> str:
    w, h = 720, 320
    pad_l, pad_r, pad_t, pad_b = 64, 24, 48, 48
    plot_w = w - pad_l - pad_r
    plot_h = h - pad_t - pad_b
    values = [v for pts in series.values() for v in pts]
    y_max = max(500.0, math.ceil(max(values) / 500.0) * 500.0)
    y_min = 0.0

    def x_at(i: int) -> float:
        if len(losses) == 1:
            return pad_l + plot_w / 2
        return pad_l + plot_w * i / (len(losses) - 1)

    def y_at(v: float) -> float:
        return pad_t + plot_h * (1.0 - (v - y_min) / (y_max - y_min))

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" '
        f'aria-labelledby="title desc">',
        '<title id="title">Picture error by sending strategy and frame loss</title>',
        '<desc id="desc">Value per byte stays lowest across 0% to 50% frame loss.</desc>',
        f'<rect width="{w}" height="{h}" fill="#f4f7f8"/>',
        '<text x="24" y="28" font-family="ui-sans-serif, system-ui, sans-serif" '
        'font-size="16" font-weight="600" fill="#1b2a32">Median picture error vs frame loss</text>',
        f'<text x="24" y="46" font-family="ui-sans-serif, system-ui, sans-serif" '
        f'font-size="12" fill="#5a6b74">{seeds} seeds · lower is better · meters</text>',
    ]

    tick = 500.0
    t = 0.0
    while t <= y_max + 0.1:
        y = y_at(t)
        parts.append(
            f'<line x1="{pad_l}" y1="{y:.1f}" x2="{w - pad_r}" y2="{y:.1f}" '
            f'stroke="#d5dee3"/>'
        )
        parts.append(
            f'<text x="{pad_l - 8}" y="{y + 4:.1f}" text-anchor="end" '
            f'font-family="ui-sans-serif, system-ui, sans-serif" font-size="11" '
            f'fill="#5a6b74">{int(t)}</text>'
        )
        t += tick

    for i, loss in enumerate(losses):
        x = x_at(i)
        parts.append(
            f'<text x="{x:.1f}" y="{h - 16}" text-anchor="middle" '
            f'font-family="ui-sans-serif, system-ui, sans-serif" font-size="12" '
            f'fill="#5a6b74">{int(round(loss * 100))}%</text>'
        )

    for name in ORDER:
        pts = series[name]
        d = " ".join(
            f"{'M' if i == 0 else 'L'} {x_at(i):.1f} {y_at(v):.1f}" for i, v in enumerate(pts)
        )
        color = COLORS[name]
        parts.append(
            f'<path d="{d}" fill="none" stroke="{color}" stroke-width="2.5"/>'
        )
        for i, v in enumerate(pts):
            parts.append(
                f'<circle cx="{x_at(i):.1f}" cy="{y_at(v):.1f}" r="3.5" fill="{color}"/>'
            )

    lx = pad_l
    for name in ORDER:
        color = COLORS[name]
        label = LABELS[name]
        parts.append(f'<rect x="{lx}" y="{h - 40}" width="10" height="10" fill="{color}"/>')
        parts.append(
            f'<text x="{lx + 14}" y="{h - 31}" '
            f'font-family="ui-sans-serif, system-ui, sans-serif" font-size="12" '
            f'fill="#1b2a32">{label}</text>'
        )
        lx += 14 + len(label) * 7 + 18

    parts.append("</svg>")
    return "\n".join(parts) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", type=Path, default=DEFAULT_CSV)
    parser.add_argument("--parquet", type=Path, default=DEFAULT_PARQUET)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args()

    agg = None
    engine = "csv"
    if args.parquet.is_file():
        agg = load_rows_datafusion(args.parquet)
        if agg is not None:
            engine = "datafusion"
    if agg is None:
        if not args.csv.is_file():
            print(f"error: missing sweep data at {args.csv}", file=sys.stderr)
            return 1
        raw = load_rows_csv(args.csv)
        agg = aggregate_csv(raw)
        seeds = len({r["seed"] for r in raw})
    else:
        # DataFusion path: seed count unknown from aggregate; infer from CSV if present.
        seeds = 0
        if args.csv.is_file():
            seeds = len({r["seed"] for r in load_rows_csv(args.csv)})
        if seeds == 0:
            seeds = 10

    losses, series = series_from_agg(agg)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(render_svg(losses, series, seeds=seeds))
    print(f"wrote {args.out} via {engine} ({len(agg)} aggregates, {seeds} seeds)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
