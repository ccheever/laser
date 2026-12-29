# Medians of paired ratios, with a 95% bootstrap interval of the median.
#   report.py CSV [A/B,A/B ...] [cpu_ns|wall_ns]
import csv, random, statistics, sys

rows = list(csv.DictReader(open(sys.argv[1])))
pairs = [p.split("/") for p in (sys.argv[2] if len(sys.argv) > 2 else "laser/rust,laser/rust_checked,rust_again/rust").split(",")]
clock = sys.argv[3] if len(sys.argv) > 3 else "cpu_ns"
random.seed(1)
def interval(xs, n=10000):
    ms = sorted(statistics.median(random.choices(xs, k=len(xs))) for _ in range(n))
    return ms[int(n * .025)], ms[int(n * .975)]
programs = list(dict.fromkeys(r["program"] for r in rows))
print("| program | " + " | ".join(" / ".join(p) for p in pairs) + f" | µs per call of {pairs[0][1]} |")
print("| --- " * (len(pairs) + 2) + "|")
for p in programs:
    t = {}
    for r in rows:
        if r["program"] == p: t.setdefault(r["side"], {})[r["round"]] = int(r[clock]) / int(r["reps"])
    out = []
    for a, b in pairs:
        xs = [t[a][k] / t[b][k] for k in t[a]]
        low, high = interval(xs)
        out.append(f"{statistics.median(xs):.3f} ({low:.3f}-{high:.3f})")
    print(f"| {p} | {' | '.join(out)} | {statistics.median(t[pairs[0][1]].values()) / 1000:.1f} |")
