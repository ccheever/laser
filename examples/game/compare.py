"""Run identical example binaries. Paths are control, experiment, output stem, cases."""
import csv
import random
import re
from statistics import median
import subprocess
import sys

rust, experiment, stem, *cases = sys.argv[1:]
rng = random.Random(0xD446A92F)
binaries = {"rust": rust, "k": experiment, "noise": rust}


def observe(binary, case):
    run = subprocess.run(["/usr/bin/time", "-l", binary, case],
                         capture_output=True, text=True, check=True)
    ns, digest = run.stdout.split()
    def count(label):
        return int(re.search(r"(\d+)\s+" + label, run.stderr)[1])
    return dict(ns=int(ns), digest=digest, instructions=count("instructions retired"),
                peak=count("peak memory footprint"), rss=count("maximum resident"),
                cpu=run.stderr.splitlines()[0].strip())


def report(samples):
    def pair(label):
        x = sorted((row[label]["ns"]/row["rust"]["ns"] - 1)*100 for row in samples)
        return [round(x[i], 2) for i in (15, 7, 23)]
    def center(key):
        return [median(row[arm][key] for row in samples) for arm in ("rust", "k")]
    return center("ns") + pair("k") + pair("noise") + center("peak") + center("instructions")


with open(stem + ".csv", "w") as raw, open(stem + ".summary.csv", "w") as table:
    out = csv.writer(raw)
    summary = csv.writer(table)
    out.writerow("case round order arm ns digest instructions peak rss cpu".split())
    summary.writerow("case rust_ns k_ns pct lo hi noise_pct noise_lo noise_hi rust_peak k_peak rust_ins k_ins".split())
    for case in cases:
        samples = []
        for i in range(-1, 31):
            row = {}
            for j, arm in enumerate(rng.sample(list(binaries), 3)):
                obs = observe(binaries[arm], case)
                row[arm] = obs
                out.writerow([case, i, j, arm, *obs.values()])
            assert len({obs["digest"] for obs in row.values()}) == 1, (i, case, row)
            if i >= 0:
                samples.append(row)
        summary.writerow([case, *report(samples)])
        raw.flush()
        table.flush()
