"""Summarize LLP 0046's raw paired samples by independent process."""
import csv
import statistics
from collections import defaultdict
from pathlib import Path


def summarize(path):
    samples = defaultdict(dict)
    with path.open() as f:
        for r in csv.DictReader(f):
            key = (r["selection"], r["mode"], r["workload"], r["case"])
            process = int(r["process"])
            if process in samples[key]:
                raise ValueError("duplicate process")
            ratios = [int(r[f"k{i}"])/int(r[f"rust{i}"]) for i in range(12)]
            samples[key][process] = statistics.median(ratios)
    for k, runs in samples.items():
        if set(runs) != set(range(9)):
            raise ValueError("incomplete series")
        q = sorted(runs.values())
        print(*k, f"{q[4]:.5f} [{q[1]:.5f}, {q[7]:.5f}]")


if __name__ == "__main__":
    here = Path(__file__).resolve().parent
    summarize(here / "calls.csv")
    for mode in ["forced", "lean"]:
        summarize(here.parent / "ibex3" / "bytecode" / f"direct-{mode}.csv")
