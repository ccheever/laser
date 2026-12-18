"""@ref LLP 0049.019.002#comparison — retain paired measurements by layout."""
import csv
from collections import defaultdict
from pathlib import Path
import json
from random import Random
from statistics import median
import sys


def collect(root):
    yield ["order", "run", "fn", "varied", "round", "rust_ns", "k_ns",
           "alternate_ns", "inline_ns", "result"]
    for order, folder in enumerate([root, root / "reversed"]):
        for name in ("one", "three"):
            before = json.loads((root / (name + ".json")).read_text())
            linked = json.loads((folder / ("linked-" + name + ".json")).read_text())
            assert linked["linked"] and linked["words"] == before["words"]
            assert linked["proof_blake3"] == before["proof_blake3"]
        for file in ("timings", "repeat"):
            cells = defaultdict(dict)
            with (folder / (file + ".csv")).open() as f:
                for mix, varied, i, mode, ns, result in csv.reader(f):
                    fn = "mix" if mix == "true" else "deposit"
                    row = cells[fn, int(varied == "true"), int(i), result]
                    assert int(mode) not in row
                    row[int(mode)] = int(ns)
            for (fn, varied, i, result), row in cells.items():
                yield [order, file, fn, varied, i, row[0], row[1], row.get(2, ""), row[3], result]
        with (folder / "common.csv").open() as f:
            for mix, varied, i, rust, k, result in csv.reader(f):
                yield [order, "common", "mix" if int(mix) else "deposit", varied,
                       i, rust, k, "", "", result]


def report(table):
    rng = Random(154)
    groups = defaultdict(list)
    with table.open() as f:
        for r in csv.DictReader(f):
            group = r["run"], r["order"], r["fn"], r["varied"]
            groups[group].append(int(r["k_ns"]) / int(r["rust_ns"]))
    assert len(groups) == 24
    for key, ratios in groups.items():
        n = len(ratios)
        assert n == (32 if key[0] == "common" else 30)
        draws = sorted(median(rng.choices(ratios, k=n)) for _ in range(10000))
        print(*key, f"{median(ratios):.3f} [{draws[250]:.3f}, {draws[9749]:.3f}]")


if __name__ == "__main__":
    path = Path(sys.argv[1])
    if len(sys.argv) > 2:
        with path.open("x") as f:
            csv.writer(f, lineterminator="\n").writerows(collect(Path(sys.argv[2])))
    report(path)
