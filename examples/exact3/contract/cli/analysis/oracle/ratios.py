"""Bootstrap the median paired cost and repeat-Rust control from raw measurements."""
import csv
from pathlib import Path
from random import Random
from statistics import median

for name in ("bench", "joined"):
    with Path(__file__).with_name(name + ".csv").open() as stream:
        rows = list(csv.DictReader(stream))
    assert len(rows) == 21
    for key in ("k_ns", "control_ns"):
        ratios = [int(row[key]) / int(row["rust_ns"]) for row in rows]
        rng = Random(143)
        samples = sorted(median(rng.choices(ratios, k=len(rows))) for _ in range(10000))
        print(name, key, *(round(x, 3) for x in (median(ratios), samples[250], samples[9749])))
