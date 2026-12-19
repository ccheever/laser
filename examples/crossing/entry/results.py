"""@ref LLP 0049.019.001#revision — paired ratios and selected intervals."""
from collections import defaultdict
import csv
import json
from pathlib import Path
import random
from statistics import median
import sys


def measurements(folder):
    for i in ("one", "two", "three"):
        before = json.loads((folder / (i + ".json")).read_text())
        after = json.loads((folder / ("linked-" + i + ".json")).read_text())
        assert before.pop("linked") is None
        link = after.pop("linked")
        assert link and before["words"] == after["words"]
        assert before["proof_blake3"] == after["proof_blake3"]
        print(i, after["symbol"], link["address"], len(before["words"]), "words")
    groups = defaultdict(lambda: defaultdict(dict))
    with (folder / "timings.csv").open() as f:
        for mix, varied, pair, mode, ns, value in csv.reader(f):
            groups[mix, varied][pair][int(mode)] = int(ns) / 2_000_000, value
    rng = random.Random(153)
    for key, group in groups.items():
        assert len(group) == 30
        rows = list(group.values())
        assert all(len({v for _, v in r.values()}) == 1 for r in rows)
        print("mix" if key[0] == "true" else "deposit",
              "mixed" if key[1] == "true" else "full")
        for mode in sorted(rows[0]):
            times = [r[mode][0] for r in rows]
            ratios = [r[mode][0] / r[0][0] for r in rows]
            draws = sorted(median(rng.choices(ratios, k=30)) for _ in range(10000))
            print(mode, f"{median(times):.3f} ns   {median(ratios):.3f}",
                  f"[{draws[250]:.3f}, {draws[9749]:.3f}]")


def control(path):
    groups = defaultdict(lambda: defaultdict(dict))
    with path.open() as f:
        for varied, pair, mode, ns, value in csv.reader(f):
            groups[varied][pair][int(mode)] = int(ns), value
    rng = random.Random(153)
    for key, group in groups.items():
        assert len(group) == 32
        rows = list(group.values())
        assert all(len({v for _, v in r.values()}) == 1 for r in rows)
        print("full" if key == "0" else "mixed")
        for mode, ref in ((1, 0), (2, 1), (3, 0)):
            ratios = [r[mode][0] / r[ref][0] for r in rows]
            draws = sorted(median(rng.choices(ratios, k=32)) for _ in range(10000))
            print(mode, "/", ref, f"{median(ratios):.3f}",
                  f"[{draws[250]:.3f}, {draws[9749]:.3f}]")


def layouts(path):
    groups = defaultdict(lambda: defaultdict(dict))
    with path.open() as f:
        for task, pair, name, ns, value in csv.reader(f):
            row = groups[task][pair]
            assert name not in row
            row[name] = int(ns), value
    assert set(groups) == {"0", "1", "2"}
    rng = random.Random(159)
    for task in sorted(groups):
        print(("full", "mixed", "empty destination")[int(task)])
        rows = list(groups[task].values())
        assert len(rows) == 32
        names = ["rust", "small", "hoist", "forward", "once", "save", "copy", "shared"]
        assert all(set(r) == set(names) and len({v for _, v in r.values()}) == 1 for r in rows)
        for name in names:
            ratios = [r["shared"][0] / r[name][0] for r in rows]
            draws = sorted(median(rng.choices(ratios, k=32)) for _ in range(10000))
            print(name, f"{median(r[name][0] for r in rows)/2e6:.3f} ns",
                  f"{median(ratios):.3f} [{draws[250]:.3f}, {draws[9749]:.3f}]")


if __name__ == "__main__":
    data = Path(sys.argv[1])
    if data.name in ('normal.csv', 'reverse.csv'):
        layouts(data)
    elif data.is_file():
        control(data)
    else:
        measurements(data)
