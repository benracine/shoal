#!/usr/bin/env python3
"""Compare circular and deforming passive puffs on a fixed horizontal transect."""

import argparse
import csv
import math
from pathlib import Path

STEP = 60
READOUT = 40 * 60
SWITCH = 30 * 60
NORTH_AT_MIDPOINT = 4900.0
TRANSECT_EAST = 6375.0
DIFFUSIVITY = 5.0
INITIAL_VARIANCE = 150.0**2
RELEASE_MG = 6e6
SHEAR = 4e-4  # d(eastward velocity)/d(northing), s⁻¹; 0.2 m/s over 500 m
FIELDS = (
    "seconds", "north_offset_m", "shape", "old_mg_m2", "new_mg_m2",
    "keep_mg_m2", "reset_mg_m2",
)


def velocity(x, y, shear):
    """Match Shoal's default eddy, then superimpose a constant eastward shear."""
    dx, dy = x - 5000.0, y - 5000.0
    radius = math.hypot(dx, dy)
    angular_rate = 0.2 / 3000.0 if radius <= 3000.0 else 0.2 * 3000.0 / radius**2
    return -dy * angular_rate + shear * (y - NORTH_AT_MIDPOINT), dx * angular_rate


def centers(shear):
    """Advect puff centers by midpoint steps, starting each release at its source."""
    for release in range(0, READOUT + STEP, STEP):
        west = release < SWITCH
        x, y = (6000.0 if west else 6750.0), NORTH_AT_MIDPOINT
        for _ in range(release, READOUT, STEP):
            u, v = velocity(x, y, shear)
            u, v = velocity(x + u * STEP / 2, y + v * STEP / 2, shear)
            x, y = x + u * STEP, y + v * STEP
        yield west, x, y, READOUT - release


def covariance(age, shear):
    """Exact 2D Gaussian covariance for uniform diffusion plus linear shear."""
    # dS/dt = A S + S A^T + 2K I, with A_xy = shear and all other A_ij = 0.
    s0 = INITIAL_VARIANCE
    stretch = shear * age
    spread = 2 * DIFFUSIVITY * age
    return (
        s0 * (1 + stretch**2) + spread * (1 + stretch**2 / 3),
        stretch * (s0 + spread / 2),
        s0 + spread,
    )


def density(dx, dy, cov):
    """Mass per area for one normalized puff, in milligrams per square meter."""
    xx, xy, yy = cov
    determinant = xx * yy - xy**2
    radius_sq = (yy * dx**2 - 2 * xy * dx * dy + xx * dy**2) / determinant
    return RELEASE_MG / (math.tau * math.sqrt(determinant)) * math.exp(-radius_sq / 2)


def profile():
    """Keep centers paired between circular and deforming added-shear cases."""
    for name, center_shear, shape_shear in (
        ("original_circular", 0.0, 0.0),
        ("added_shear_circular", SHEAR, 0.0),
        ("added_shear_deforming", SHEAR, SHEAR),
    ):
        puffs = [(west, x, y, covariance(age, shape_shear))
                 for west, x, y, age in centers(center_shear)]
        for offset in range(-500, 1001, 25):
            north = NORTH_AT_MIDPOINT + offset
            old, new = 0.0, 0.0
            for west, x, y, cov in puffs:
                c = density(TRANSECT_EAST - x, north - y, cov)
                if west:
                    old += c
                else:
                    new += c
            yield READOUT, offset, name, old, new, old + new, new


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out", type=Path, default=Path("output/passive-plume/sensitivity-transect.csv")
    )
    path = parser.parse_args().out
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow(FIELDS)
        for time, offset, shape, *concentrations in profile():
            writer.writerow([time, offset, shape, *(f"{c:.4f}" for c in concentrations)])


if __name__ == "__main__":
    main()
