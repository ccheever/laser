"""Measure what a call costs, three times, and judge by the rule in README.md.

    python3 -B one/js/clock.py            builds, measures, writes clock-1.csv to clock-3.csv and clock.txt
    python3 -B one/js/clock.py --judge    only reads the CSV files again"""
import csv
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUNS = [HERE / f"clock-{i}.csv" for i in (1, 2, 3)]
COPY = "the second copy of Laser"
SLOW = ["total of 1000 objects and the last is odd", "total of 10 objects and the last is odd", "total of 1000 objects with an object in them", "total of 10 objects with an object in them",
        "total of 1000 objects with a typed array in them", "total of 10 objects with a typed array in them"]
LIMITS = [*((f"{f} of 1000 objects", w, x) for f in ("total", "count") for w, x in (("copying", 0.1), ("the view", 0.65))),
          *((f"{f} of 10 objects", w, x) for f in ("total", "count") for w, x in (("copying", 0.2), ("the view", 1.0))),
          *((w, "copying", 1.1) for w in ("total of 0 objects", "total of 1 object", *SLOW))]


def measure():
    crate = HERE / "bridge"
    subprocess.run(["cargo", "build", "--release", "--offline", "--example", "clock"], cwd=crate, check=True)
    with tempfile.TemporaryDirectory() as d:
        libs = [Path(d, f"rows_{k}.dylib") for k in "ab"]
        for lib in libs:
            subprocess.run([sys.executable, "-B", HERE.parents[1] / "r/laser.py", "build", crate / "rows.lsrr", "--js", "-o", lib], check=True)
        for out in RUNS:
            subprocess.run([Path(os.environ.get("CARGO_TARGET_DIR", crate / "target"), "release/examples/clock"), *libs, out], check=True, stdout=subprocess.DEVNULL)


def middle(x):
    """The median, and between which two the true one lies in 97 of 100 cases."""
    x = sorted(x)
    return x[20], x[13], x[27]


def read(path):
    all_ = {}
    for r in csv.DictReader(path.open()):
        all_.setdefault((r["workload"], r["way"]), []).append(float(r["ns_per_call"]))
    assert all(len(x) == 41 for x in all_.values()), "a way without 41 rounds"
    return all_


def ratio(run, workload, way):
    return middle([a / b for a, b in zip(run[workload, "Laser"], run[workload, way])])


def judge():
    runs = [read(p) for p in RUNS]
    show = lambda r: f"{r[0]:.3f} [{r[1]:.3f}, {r[2]:.3f}]"
    L = ["Laser's time as a part of the other's: the median of 41 ratios, and in brackets where the true median lies in 97 of 100 cases, for each of three runs.", ""]
    L.append(f"{'workload':<50}{'against':<10}{'limit':>6}  {'run 1':<23}{'run 2':<23}{'run 3':<23}")
    for w, way, limit in LIMITS:
        r = [ratio(x, w, way) for x in runs]
        says = "met" if all(x[2] <= limit for x in r) else "MISSED" if any(x[1] > limit for x in r) else "undecided"
        L.append(f"{w:<50}{way:<10}{limit:>6}  {''.join(f'{show(x):<23}' for x in r)}{says}")
    L += ["", "The second copy of Laser, which should be 1:"]
    for w in dict.fromkeys(w for w, _ in runs[0]):
        L.append(f"{w:<60}{''.join(f'{show(ratio(x, w, COPY)):<23}' for x in runs)}")
    L += ["", "Nanoseconds for a call, median of each run, and what part of that Laser takes:"]
    for w, way in runs[0]:
        ns = [middle(x[w, way])[0] for x in runs]
        L.append(f"{w:<50}{way:<42}{''.join(f'{x:>11.1f}' for x in ns)}   {'' if way == 'Laser' else '  '.join(show(ratio(x, w, way)) for x in runs)}")
    text = "\n".join(L) + "\n"
    (HERE / "clock.txt").write_text(text)
    print(text)


if __name__ == "__main__":
    if "--judge" not in sys.argv:
        measure()
    judge()
