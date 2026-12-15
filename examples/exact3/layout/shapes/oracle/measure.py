"""Paired process measurements on macOS. Times are internal to the driver."""
import csv
import os
from pathlib import Path
import re
from statistics import median
import subprocess

scratch = Path(os.environ["LANE_ROOT"]) / "scratch"
exe = scratch / "release/compare"
checksum = None


def sample(mode):
    global checksum
    run = subprocess.run(["/usr/bin/time", "-l", exe, mode], capture_output=True,
                         text=True, check=True)
    ns, actual = map(int, run.stdout.split())
    if checksum is None:
        checksum = actual
    assert checksum == actual
    fields = ["maximum resident set size", "instructions retired", "peak memory footprint"]
    counters = [int(re.search(r"(\d+)\s+" + field, run.stderr).group(1)) for field in fields]
    return [ns, *counters]


modes = ["rust", "k", "control"]
rows = []
with (scratch / "samples.csv").open("w") as f:
    writer = csv.writer(f, lineterminator="\n")
    writer.writerow(["round", "order", "load"] + [
        f"{m}_{field}" for m in modes for field in ("ns", "rss", "instructions", "footprint")
    ])
    for i in range(-1, 12):
        order = modes[i % 3:] + modes[:i % 3]
        if i % 2:
            order.reverse()
        load = subprocess.check_output(["uptime"], text=True).strip()
        results = {m: sample("rust" if m == "control" else m) for m in order}
        if i >= 0:
            rows.append(results)
            writer.writerow([i + 1, " ".join(order), load] + sum((results[m] for m in modes), []))
print("checksum", checksum)
for m in modes:
    changes = [100 * (row[m][0] / row["rust"][0] - 1) for row in rows]
    print(m, "median ns/rss/instructions/footprint", list(map(median, zip(*(r[m] for r in rows)))))
    print("paired % min/median/max", min(changes), median(changes), max(changes))
