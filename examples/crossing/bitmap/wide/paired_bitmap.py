"""Ratio below one favors the numerator. Preserve each paired process."""
import csv
from pathlib import Path
from statistics import median
import math
import random
import sys

SIZES = (32,512,4096,32768,262144)
K = ("gold","byte","wide","split","early","short")
CONTROLS = ("natural","tuned","matched","guard","guard_dot","repeat")
RAW = ("neon","dot")


def ratio(rows, a, b):
    ratios = [[p[a]/p[b] for p in link] for link in rows]
    rng = random.Random(132)
    samples = sorted(median(median(rng.choices(link, k=len(link)))
                            for link in rng.choices(ratios, k=4)) for _ in range(4000))
    return median(map(median, ratios)), samples[99], samples[3899]


def results(path):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            key = (int(row["bytes"]), row["order"], int(row["link"]), int(row["trial"]))
            values = cells.setdefault(key, {})
            arm, ns = row["arm"], float(row["ns"])
            assert arm not in values and ns > 0 and math.isfinite(ns)
            values[arm] = ns
    assert len(cells) == 5*2*4*40
    for size in SIZES:
        controls = CONTROLS + (RAW if size <= 32768 else ())
        for order in ("first","last"):
            data = [[cells[size,order,i,j] for j in range(40)] for i in range(4)]
            arms = {*K, *controls, *("p"+a for a in K)}
            assert all(row.keys() == arms for link in data for row in link)
            print(size, order, "ns", *(a+"="+format(median(p[a] for link in data for p in link), ".3f")
                                        for a in sorted(arms)))
            pairs = [("wide",b) for b in (*controls,"gold","short","split","early","pwide")]
            pairs += [("byte","gold"), ("early","byte"), ("early","gold"), ("early","pearly")]
            pairs += [("early", b) for b in controls if b != "repeat"]
            for a,b in pairs:
                point, lo, hi = ratio(data,a,b)
                print(size, order, a+"/"+b, f"{point:.3f} [{lo:.3f}, {hi:.3f}]")


if __name__ == "__main__":
    assert __debug__
    results(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name("samples.csv"))
