"""Paired warm-process timings with a second Rust invocation for noise."""
import csv
from pathlib import Path
import random
from statistics import median, quantiles
import subprocess
import sys


def measure(task):
    order = random.Random(0x019CE)
    samples = []
    check = None
    with Path(task + ".csv").open("w") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["round", "order", "rust_ns", "k_ns", "repeat_ns",
                         "rust_kib", "k_kib", "repeat_kib", "checksum"])
        for i in range(16):
            arms = ["rust", "k", "repeat"]
            order.shuffle(arms)
            times, peaks = {}, {}
            for arm in arms:
                proc = subprocess.run(
                    ["/usr/bin/time", "-f", "%M", "./oracle", task, arm],
                    capture_output=True, text=True, check=True)
                ns, checksum = proc.stdout.split()
                check = check or checksum
                assert check == checksum
                times[arm] = int(ns)
                peaks[arm] = int(proc.stderr.strip())
            keys = ["rust", "k", "repeat"]
            row = [times[a] for a in keys] + [peaks[a] for a in keys]
            writer.writerow([i, "/".join(arms), *row, check])
            if i:
                samples.append(row)
    print(task, "median ns and KiB", list(map(median, zip(*samples))))
    for arm, name in [(1, "K"), (2, "repeat Rust")]:
        changes = [100 * (s[arm] / s[0] - 1) for s in samples]
        print(name, "Q1, median, Q3 paired %", [round(x, 2) for x in quantiles(changes)])


for workload in sys.argv[1:]:
    measure(workload)
