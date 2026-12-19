"""Summarize paired two-visit timings. One input file per linked image."""
# @ref LLP 0049.017.011#following-the-outer-call
import csv
import random
import statistics
import sys
from pathlib import Path


ARMS = ("linked", "portable", "clang", "gold", "scalar", "tuned")
FAMILIES = ("append", "pairs", "mixed", "capacity")
REPS = {17: 12288, 257: 1024, 4096: 64}
ROUNDS = 24


def read(path):
    cells = {(n, f): {} for n in REPS for f in range(len(FAMILIES))}
    with path.open(newline="") as src:
        data = csv.DictReader(src)
        if data.fieldnames != ["round", "size", "family", "reps", *ARMS]:
            raise ValueError("unexpected comparison")
        for row in data:
            n, f, turn, reps = (int(row[k]) for k in ("size", "family", "round", "reps"))
            cell = cells[n, f]
            if turn in cell or turn not in range(ROUNDS) or reps != REPS[n]:
                raise ValueError("unexpected round or repetition count")
            values = [int(row[k]) / reps for k in ARMS]
            if min(values) <= 0:
                raise ValueError("invalid time")
            cell[turn] = values
    if any(len(c) != ROUNDS for c in cells.values()):
        raise ValueError("incomplete run")
    return cells


def ratio(pairs, samples):
    med = statistics.median
    # Resample whole rounds inside each cell, preserving each comparison.
    estimates = sorted(med([pairs[i] for i in indices]) for indices in samples)
    return f"{med(pairs):.3f}[{estimates[99]:.3f},{estimates[3899]:.3f}]"


def report(path):
    cells = read(path)
    print(path.name, "median ns per visit pair", *ARMS)
    for (n, f), cell in cells.items():
        times = zip(*(cell[i] for i in range(ROUNDS)))
        print(n, FAMILIES[f], *(f"{statistics.median(t):.2f}" for t in times))
    print(path.name, "median linked / control [paired bootstrap 95%]", *ARMS[1:])
    rng = random.Random(7261)
    samples = [rng.choices(range(ROUNDS), k=ROUNDS) for _ in range(4000)]
    for (n, f), cell in cells.items():
        results = []
        for arm in range(1, len(ARMS)):
            pairs = [cell[i][0] / cell[i][arm] for i in range(ROUNDS)]
            results.append(ratio(pairs, samples))
        print(n, FAMILIES[f], *results)


if __name__ == "__main__":
    for name in sys.argv[1:]:
        report(Path(name))
