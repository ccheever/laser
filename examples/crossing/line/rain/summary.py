"""Summarize local tuning runs. Ranges are empirical, not confidence intervals."""
import csv
import statistics
import sys
from collections import defaultdict

groups = defaultdict(list)
for row in csv.DictReader(sys.stdin):
    key = tuple(row[k] for k in ("length", "stop", "work", "comparison"))
    groups[key].append((float(row["first_column_ns"]), float(row["second_column_ns"])))

print("   n stop  work        pairing      median A median B  paired B/A, p10..p90")
for key, values in groups.items():
    a,b = zip(*values)
    ratios = [y/x for x,y in values]
    q = statistics.quantiles(ratios, n=10, method="inclusive")
    print("%4s %-5s %-11s %-10s %9.2f %8.2f  %.3f  %.3f..%.3f" % (
        *key,statistics.median(a),statistics.median(b),statistics.median(ratios),q[0],q[-1]))
