"""Run the shared CSS benchmark plus a tree workload with native RSS measurement."""
from pathlib import Path
from statistics import median
import json, os, re, shutil, subprocess, sys

sys.path.insert(0, str(Path("oracle").resolve()))
import check

def measure(bins):
    expected = None
    samples = []
    for i in range(9):
        sample = {}
        order = ["stock", "integrated", "control"]
        order = order[i % 3:] + order[:i % 3]
        for key in reversed(order) if i % 2 else order:
            timer = ["-l"] if sys.platform == "darwin" else ["-f", "%M KiB"]
            result = subprocess.run([shutil.which("time"), *timer, bins.get(key, bins["stock"])],
                                    text=True, capture_output=True, check=True)
            *answers, totals = result.stdout.splitlines()
            ns, checksum = map(int, totals.split())
            if expected is None:
                expected = answers, checksum
            assert expected == (answers, checksum)
            rss = re.search(r"(\d+)\s+(maximum resident set size|KiB)", result.stderr)
            size = int(rss[1]) * (1024 if rss[2] == "KiB" else 1)
            sample[key] = dict(ns=ns, peak_rss_bytes=size)
        print(sample, flush=True)
        samples.append(sample)
    return dict(samples=samples, outputs=expected,
                paired_change_pct=median(100*(s["integrated"]["ns"]/s["stock"]["ns"]-1) for s in samples))

def benchmark(work, cargo, env, report):
    for name, folder in (("fallback", Path("oracle")), ("chain", Path("tree/oracle"))):
        bins = {}
        for variant in ["stock", "integrated"]:
            examples = work/variant/"kernel/style/examples"
            shutil.copy(folder/"bench.rs", examples/(name+".rs"))
            shutil.copy("tree/oracle/reference.inc", examples/"tree_reference.inc")
            cargo(variant, "build", "-p", "exact-kernel-style", "--example", name,
                  env=env if variant=="integrated" else None)
            bins[variant] = check.target/variant/"release/examples"/name
        print(name, flush=True)
        report[name] = measure(bins)

