"""Summarize paired rounds within each build. No pooling across invocations."""
import csv
from pathlib import Path
import statistics
import sys

NAMES = ["P+K", "P+Rust", "repeat", "P", "Rust", "group4", "hot", "ordered"]


def collect(files):
    write = csv.writer(sys.stdout, lineterminator="\n")
    write.writerow(["run", "shape", "round", "calls", "total", *NAMES])
    for run, file in enumerate(files, 1):
        parts = {}
        with open(file) as src:
            for row in csv.DictReader(src):
                key = tuple(row[k] for k in ["shape", "round", "calls", "total"])
                if row["name"] in parts.setdefault(key, {}):
                    raise ValueError("duplicate entry")
                parts[key][row["name"]] = row["ns"]
        for key, times in parts.items():
            if set(times) != set(NAMES):
                raise ValueError("incomplete pair")
            write.writerow([run, *key, *(times[n] for n in NAMES)])


def overview():
    samples = {}
    with Path(__file__).with_name("runs.csv").open() as src:
        for row in csv.DictReader(src):
            samples.setdefault((row["shape"], row["run"]), []).append(row)
    print("Shape, run, K ns, K / " + ", K / ".join(NAMES[1:]) + ", repeat / P+Rust")
    for (shape, run), part in samples.items():
        if len(part) != 21 or sorted(int(x["round"]) for x in part) != list(range(1,22)):
            raise ValueError("incomplete rounds")
        def paired(a, b):
            return round(statistics.median(int(r[a])/int(r[b]) for r in part), 3)
        print(shape, run, paired("P+K","calls"), *(paired("P+K", n) for n in NAMES[1:]),
              paired("repeat", "P+Rust"))


if __name__ == "__main__":
    if len(sys.argv) > 1:
        collect(sys.argv[1:])
    else:
        overview()
