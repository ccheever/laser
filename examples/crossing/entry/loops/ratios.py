"""Pair by input batch. Print median ratios and sign intervals."""
import csv
from pathlib import Path
import sys

columns = ["top", "bottom", "ordered", "iterator", "indexed", "fused"]
data = {}
for run, file in enumerate(sys.argv[1:]):
    with open(file) as f:
        for row in csv.DictReader(f):
            key = run, row["mode"], int(row["n"]), int(row["pct"]), int(row["round"])
            group = data.setdefault(key, {})
            assert row["arm"] not in group
            group[row["arm"]] = int(row["ns"])

if data:
    with Path("paired.csv").open("w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["run", "mode", "n", "pct", "round"] + columns)
        for key, values in sorted(data.items()):
            out.writerow(list(key) + [values.get(c, "") for c in columns])
else:
    with Path(__file__).with_name("paired.csv").open() as f:
        for r in csv.DictReader(f):
            key = int(r["run"]), r["mode"], int(r["n"]), int(r["pct"]), int(r["round"])
            data[key] = {c: int(r[c]) for c in columns if r[c]}

print("run mode n pct  bottom time (ns per batch), bottom / top, ordered, iterator, indexed, fused")
for key in sorted({k[:-1] for k in data}):
    rows = [data[key + (i,)] for i in range(1, 22)]
    results = []
    for c in columns:
        if c == "bottom" or (c == "fused" and key[1] == "writer"):
            continue
        v = sorted(r["bottom"] / r[c] for r in rows)
        results.append(f"{v[10]:.3f} [{v[5]:.3f}, {v[15]:.3f}]")
    print(*key, sorted(r["bottom"] for r in rows)[10], *results)
