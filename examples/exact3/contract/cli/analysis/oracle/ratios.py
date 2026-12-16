"""Bootstrap the median paired cost and repeat-Rust control from raw measurements."""
import csv
from itertools import groupby
from pathlib import Path
from random import Random
from statistics import median

for name in ("bench", "joined", "cost"):
    with Path(__file__).with_name(name + ".csv").open() as stream:
        for section, batch in groupby(csv.DictReader(stream), lambda row: row.get("section", name)):
            rows = list(batch)
            assert len(rows) == 21
            for key in ("k_ns", "control_ns"):
                ratios = [int(row[key]) / int(row["rust_ns"]) for row in rows]
                rng = Random(143)
                samples = sorted(median(rng.choices(ratios, k=len(rows))) for _ in range(10000))
                print(section, key, *(round(x, 3) for x in (median(ratios), samples[250], samples[9749])))
