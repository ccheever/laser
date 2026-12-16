"""Summarize --placement --bench logs as paired process estimates."""

import csv
import random
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median


def summarize(out, revision, log):
    results = defaultdict(dict)
    hashes = []
    for line in log.read_text().splitlines():
        if line.startswith("linked placement "):
            hashes.append(line.split()[-1])
        if not line.startswith("ns "):
            continue
        _, app, case, process, sample, left, right = line.split()
        key = int(process), int(sample)
        pairs = results[app, case]
        if key in pairs or min(int(left), int(right)) <= 0:
            raise ValueError(f"invalid pair {line}")
        pairs[key] = int(left), int(right)
    if len(hashes) != 2 or len(results) != 40:
        raise ValueError(f"incomplete placement run in {log}")
    for (app, case), pairs in sorted(results.items()):
        if pairs.keys() != {(i, j) for i in range(9) for j in range(12)}:
            raise ValueError(f"missing pair in {app} {case}")
        ratios = [median(pairs[i, j][1]/pairs[i, j][0] for j in range(12)) for i in range(9)]
        rng = random.Random(46)
        samples = sorted(median(rng.choices(ratios, k=9)) for _ in range(10000))
        left, right = zip(*pairs.values())
        stats = [median(ratios), samples[249], samples[9749], *ratios]
        out.writerow([revision, app, case, median(left), median(right),
                      *(f"{x:.5f}" for x in stats), hashes[0]])


if __name__ == "__main__":
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["revision", "app", "case", "left_ns", "right_ns", "ratio", "low", "high",
                  *(f"p{i}" for i in range(9)), "timed_sha256"])
    for arg in sys.argv[1:]:
        revision, log = arg.split("=", 1)
        summarize(out, revision, Path(log))
