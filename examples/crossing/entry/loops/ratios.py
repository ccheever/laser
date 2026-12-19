"""Pair by input batch. Print median ratios and sign intervals."""
import argparse
import csv
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("measurements", nargs="*", type=Path)
parser.add_argument("--recorded", type=Path, help="summarize a paired table")
parser.add_argument("--save", type=Path, help="create a paired table from raw runs")
parser.add_argument("--arm", default="bottom", help="numerator of each time ratio")
args = parser.parse_args()
if not __debug__:
    parser.error("run Python with assertions enabled")
if (args.recorded and args.measurements) or (args.save and not args.measurements):
    parser.error("use --recorded by itself or --save with raw runs")

legacy = ["top", "bottom", "ordered", "iterator", "indexed", "fused"]
decisions = ["choose", "total", "weight", "scalar"]
groups = ["two", "pairs", "split", "four", "stride", "both", "narrow", "grouped"]
choices = ["batch", "lanes", "early"]
simd = ['vector', 'eight', 'duo', 'ramp', 'peeled', 'intrinsic', 'intrinsic16', 'same']
blocks = ["dispatch", "stair", "intrinsic16", "duo", "ramp", "peeled", "intrinsic", "same", "inline8", "inline16", "rust", "alternate", "fused", "fused4"]
ranges = ["traverse", "exchange", "pipeline", "cascade", "two", "dispatch", "stair", "ordered", "abi", "abi8", "abi16",
          "rust", "inline16", "fused", "fused4", "repeat"]
calibration = ["calibrate", "three", "inline3", "fused3", "tuned", "external3"]
edits = calibration + ["queued", "packed", "stream", "quarter", "neon8", "neon16", "again"]
columns = legacy[:2] + decisions + groups + ["turn"] + choices + simd + legacy[2:]
data = {}
for run, file in enumerate(args.measurements):
    with file.open() as f:
        for row in csv.DictReader(f):
            key = run, row["mode"], int(row["n"]), int(row["pct"]), int(row["round"])
            group = data.setdefault(key, {})
            assert row["arm"] not in group
            group[row["arm"]] = int(row["ns"])

if not args.measurements:
    with (args.recorded or Path(__file__).with_name("paired.csv")).open() as f:
        for r in csv.DictReader(f):
            key = int(r["run"]), r["mode"], int(r["n"]), int(r["pct"]), int(r["round"])
            assert key not in data
            data[key] = {c: int(r[c]) for c in columns + blocks + ranges + edits + ["external16"] if r.get(c)}

if not any("duo" in row for row in data.values()):
    columns = [c for c in columns if c not in simd]
if not any("batch" in row for row in data.values()):
    columns = [c for c in columns if c not in choices]
if not any("turn" in row for row in data.values()):
    columns.remove("turn")
if not any("four" in row for row in data.values()):
    columns = legacy[:2] + decisions + legacy[2:]
if not any("weight" in row for row in data.values()):
    columns = legacy
if any("dispatch" in row for row in data.values()):
    columns = blocks
if any("cascade" in row for row in data.values()):
    if any("tuned" in row for row in data.values()):
        ranges.append("external16")
    else:
        calibration = calibration[:4]
    columns = ranges + calibration
if any("stream" in row for row in data.values()):
    columns = edits
if not data or args.arm not in columns:
    parser.error("empty input or missing arm")


def expected(mode):
    if columns == edits:
        assert mode == "edits"
        return set(columns)
    if columns == ranges + calibration:
        assert mode in ("ranges", "calibration")
        return set(ranges if mode == "ranges" else calibration)
    if columns == blocks:
        assert mode in ("reader", "chain")
        return set(columns[:-3] if mode == "reader" else columns)
    if mode == "writer":
        return set(columns) & {"top", "bottom", "stride", "turn", "iterator", "indexed", "ordered"}
    if mode == "reader" and columns != legacy:
        return set(columns) - {"top", "stride", "both", "turn", "early", "same", "fused"}
    assert mode == "chain"
    return set(columns)


for (_, mode, _, _, i), row in data.items():
    assert row.keys() == expected(mode) and 1 <= i <= 21 and min(row.values()) > 0
print("run mode n pct ", args.arm, "time (ns per batch),", args.arm, "/",
      ", ".join(c for c in columns if c != args.arm))
for key in sorted({k[:-1] for k in data}):
    rows = [data[key + (i,)] for i in range(1, 22)]
    if args.arm not in rows[0]:
        continue
    results = []
    for c in columns:
        if c == args.arm:
            continue
        if c not in rows[0]:
            results.append("-")
            continue
        v = sorted(r[args.arm] / r[c] for r in rows)
        results.append(f"{v[10]:.3f} [{v[5]:.3f}, {v[15]:.3f}]")
    print(*key, sorted(r[args.arm] for r in rows)[10], *results)

if args.measurements:
    with (args.save or Path("paired.csv")).open("x") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["run", "mode", "n", "pct", "round"] + columns)
        for key, values in sorted(data.items()):
            out.writerow(list(key) + [values.get(c, "") for c in columns])
