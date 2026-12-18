"""Paired process ratios with link placements resampled within each order."""
from pathlib import Path
from statistics import median
import csv
import math
import random
import sys

SIZES = (32, 512, 4096, 32768)
CONTROL = ("natural","tuned","neon","dot","guard","guard_dot")
ARMS = {*CONTROL, "blue", "gold", "blue_repeat", "pblue", "pgold"}
PAIRS = [(a, b) for a in ("blue", "gold") for b in CONTROL+("p"+a,)]
PAIRS.extend([("blue", "gold"), ("blue", "blue_repeat")])


def ratio(data, a, b):
    ratios = [[p[a]/p[b] for p in link] for link in data]
    rng = random.Random(131)
    steps = sorted(median(median(rng.choices(row, k=22))
                          for row in rng.choices(ratios, k=4)) for _ in range(4000))
    return median(map(median,ratios)), steps[99], steps[3899]


def results(path):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            key = (int(row["bytes"]),row["order"],int(row["link"]),int(row["trial"]))
            c = cells.setdefault(key, {})
            arm, ns = row["arm"], float(row["ns"])
            assert arm not in c and ns > 0 and math.isfinite(ns)
            c[arm] = ns
    assert len(cells)==4*2*4*22 and all(c.keys()==ARMS for c in cells.values())
    for size in SIZES:
        for order in ("first","last"):
            data = [[cells[size,order,i,j] for j in range(22)] for i in range(4)]
            print(size, order, "ns", *(a+"="+format(median(p[a] for row in data for p in row), ".3f")
                                        for a in sorted(ARMS)))
            for a,b in PAIRS:
                point, lo, hi = ratio(data,a,b)
                print(size,order,a+"/"+b,f"{point:.3f} [{lo:.3f}, {hi:.3f}]")


if __name__ == "__main__":
    assert __debug__
    results(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name("samples.csv"))
