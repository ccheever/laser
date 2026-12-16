"""Report within-pair time ratios from the checked-in bench outputs."""
from pathlib import Path
import csv
import random
import statistics
import sys


def summarize(path):
    with path.open() as f:
        print(next(f).strip())
        rows = list(csv.DictReader(f))
    rng = random.Random(1209)
    if "equivalent_ns" in rows[0]:
        pairs = [("adapter","equivalent"),("adapter","stock"),("repeat","stock")]
    elif "whole_k_ns" in rows[0]:
        pairs = [("adapter","stock"),("whole_k","stock"),("stock_repeat","stock")]
    elif "linear_ns" in rows[0]:
        pairs = [("adapter","tree"),("adapter","linear"),("tree_repeat","tree")]
    elif "workload" in rows[0]:
        pairs = [("adapter","tree"),("adapter","sorted"),("tree_repeat","tree")]
    else:
        pairs = [("adapter","shipping"),("k","two_pass"),("shipping_repeat","shipping")]
    for workload in dict.fromkeys(row.get("workload","writer") for row in rows):
        active = pairs
        if workload == "transitions":
            active = [("adapter","equivalent"),("repeat","equivalent")]
        for a,b in active:
            ratios = [int(row[a+"_ns"])/int(row[b+"_ns"]) for row in rows
                      if row.get("workload","writer")==workload]
            low,median,high = statistics.quantiles(ratios,method="inclusive")
            boot = sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(10000))
            print(f"{workload} {a}/{b} n={len(ratios)} median={median:.3f} quartiles={low:.3f},{high:.3f} "
                  f"bootstrap95={boot[249]:.3f},{boot[9749]:.3f}")


for name in sys.argv[1:] or ["oracle/paired.txt","oracle/paired-names.txt","oracle/paired-reader.txt","oracle/paired-pending.txt","oracle/paired-paused.txt"]:
    summarize(Path(name))
