"""Analyze raw paired batches. Reject duplicate, missing or extra timed rows."""
from collections import defaultdict
import math
from pathlib import Path
from random import Random
from statistics import median
import sys

KINDS = ["rows_rust", "rows_noise", "rows_guard", "rows_baseline",
         "live_rust", "live_noise", "live_guard", "live_baseline", "live_shipping"]


def summarize(path):
    groups = defaultdict(dict)
    for row in path.read_text().splitlines():
        if not row.startswith("ns "):
            continue
        _, app, kind, process, pair, left, right = row.split()
        pairs = groups[app, kind]
        key = int(process), int(pair)
        if key in pairs or min(int(left), int(right)) <= 0:
            raise ValueError(row)
        pairs[key] = math.log(int(right)/int(left))
    cells = {(app, kind) for app in ("mini", "dashboard") for kind in KINDS}
    if ("mini", "live_pcs") in groups:
        cells.update((a, "live_pcs") for a in ("mini", "dashboard"))
    if ("mini", "live_native") in groups:
        extra = ["live_native", "live_convert", "live_checked", "live_validate"]
        extra += [a+"_"+b for a in ("live", "rows") for b in ("split","delta","kchange","rchange")]
        cells.update((a, k) for a in ("mini", "dashboard") for k in extra)
    if ("mini", "live_decoder") in groups:
        extra = ["live_decoder"]
        extra += [a+"_"+b for a in ("live","rows") for b in ("clang","lowering","forced")]
        cells.update((a, k) for a in ("mini", "dashboard") for k in extra)
    if set(groups) != cells:
        raise ValueError("coverage")
    rng = Random(17)
    for cell in sorted(groups):
        times = groups[cell]
        if set(times) != {(p, i) for p in range(10) for i in range(12)}:
            raise ValueError(cell)
        values = [median(times[p, i] for i in range(12)) for p in range(10)]
        draws = sorted(median(rng.choices(values, k=10)) for _ in range(10000))
        print(*cell, *(f"{math.exp(x):.4f}" for x in (median(values), draws[249], draws[9749])))


if __name__ == "__main__":
    summarize(Path(sys.argv[1]))
