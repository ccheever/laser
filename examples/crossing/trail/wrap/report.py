"""Summarize paired reader or two-visit timings. One input file per linked image."""
# @ref LLP 0049.017.011#following-the-outer-call
import csv
import random
import statistics
import sys
from pathlib import Path


DEFAULT = ("linked", "portable", "clang", "gold", "scalar", "tuned")
FAMILIES = ("append", "pairs", "mixed", "capacity")
REPS = {17: 12288, 257: 1024, 4096: 64}
READERS = ("linked", "previous", "portable", "gold", "tuned")
SIZES = (0, 1, 4, 15, 16, 17, 31, 32, 33, 257, 4096)


# @ref LLP 0049.017.011#replacing-the-reader
def read(path):
    with path.open(newline="") as src:
        return parse(src)


def parse(src):
    data = csv.DictReader(src)
    if data.fieldnames == ["round", "size", "reps", *READERS]:
        arms, rounds, families = READERS, 30, ("reader",)
        repeat = {n: 524288 // (n + 16) for n in SIZES}
    else:
        arms, rounds, families, repeat = DEFAULT, 24, FAMILIES, REPS
        if data.fieldnames and "previous" in data.fieldnames:
            arms = (*DEFAULT[:2], "previous", *DEFAULT[3:])
        # @ref LLP 0049.017.011#replacing-the-writer
        if data.fieldnames and {"step","matched","renew"}.intersection(data.fieldnames):
            match, = {"step","matched","renew"}.intersection(data.fieldnames)
            arms = (*DEFAULT[:2], "previous", "gold", match, "tuned")
            if "four" in data.fieldnames:
                arms = (*arms, "four", "retained")
        if data.fieldnames != ["round", "size", "family", "reps", *arms]:
            raise ValueError("unexpected comparison")
    cells = {(n, f): {} for n in repeat for f in range(len(families))}
    for row in data:
        n, turn, reps = (int(row[k]) for k in ("size", "round", "reps"))
        cell = cells[n, int(row.get("family", 0))]
        if turn in cell or turn not in range(rounds) or reps != repeat[n] or None in row:
            raise ValueError("unexpected round or repetition count")
        values = [int(row[k]) / reps for k in arms]
        if min(values) <= 0:
            raise ValueError("invalid time")
        cell[turn] = values
    if any(len(c) != rounds for c in cells.values()):
        raise ValueError("incomplete run")
    return cells, arms, rounds, families


def ratio(pairs, samples):
    med = statistics.median
    # Resample whole rounds inside each cell, preserving each comparison.
    estimates = sorted(med([pairs[i] for i in indices]) for indices in samples)
    return f"{med(pairs):.3f}[{estimates[99]:.3f},{estimates[3899]:.3f}]"


def report(path):
    cells, arms, rounds, families = read(path)
    unit = "reader call" if arms == READERS else "visit pair"
    print(path.name, "median ns per", unit, *arms)
    for (n, f), cell in cells.items():
        times = zip(*(cell[i] for i in range(rounds)))
        print(n, families[f], *(f"{statistics.median(t):.2f}" for t in times))
    print(path.name, "median linked / control [paired bootstrap 95%]", *arms[1:])
    rng = random.Random(7261)
    samples = [rng.choices(range(rounds), k=rounds) for _ in range(4000)]
    for (n, f), cell in cells.items():
        results = []
        for arm in range(1, len(arms)):
            pairs = [cell[i][0] / cell[i][arm] for i in range(rounds)]
            results.append(ratio(pairs, samples))
        print(n, families[f], *results)


if __name__ == "__main__":
    for name in sys.argv[1:]:
        report(Path(name))
