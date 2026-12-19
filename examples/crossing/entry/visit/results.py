"""Summarize a paired visit trial and verify balance in every time slot."""
import csv
import sys
from collections import Counter, defaultdict
from statistics import median, quantiles

groups = defaultdict(lambda: defaultdict(dict))
with open(sys.argv[1]) as stream:
    for row in csv.DictReader(stream):
        key = (row["workload"], int(row["size"]), int(row["placement"]))
        arms = groups[key][int(row["round"])]
        if len(row["arm"].split()) != len(row["ns"].split()):
            raise ValueError("count mismatch")
        for arm,value in zip(row["arm"].split(),row["ns"].split()):
            if arm in arms:
                raise ValueError("duplicate arm")
            arms[arm] = int(value)/int(row["batch"])


def describe(xs):
    q = quantiles(xs, n=4, method="inclusive")
    return f"{median(xs):.3f} [{q[0]:.3f}, {q[2]:.3f}]"


print("workload words placement pairs each-position K-ns/call K/Rust K/scalar K/calls K/inner K/duplicate bottom/K bottom/Rust early/K thin/K thin/Rust K/source-order")
for key, trials in sorted(groups.items()):
    rows = trials.values()
    tags = ["rust","scalar","calls","inner","same"]
    expected = {"k","bottom",*tags}
    if key[0] == "lift":
        expected.update(["thin","early","ordered"])
    counts = Counter((arm,pos) for r in rows for pos,arm in enumerate(r))
    if any(set(r)!=expected for r in rows) or len(counts)!=len(expected)**2 or len(set(counts.values()))!=1:
        raise ValueError(f"unbalanced arm positions in {key}")
    ratios = [describe([r["k"]/r[tag] for r in rows]) for tag in tags]
    ratios += [describe([r["bottom"]/r[tag] for r in rows]) for tag in ("k","rust")]
    if key[0] == "lift":
        ratios.append(describe([r["early"]/r["k"] for r in rows]))
        ratios += [describe([r["thin"]/r[tag] for r in rows]) for tag in ("k","rust")]
        ratios.append(describe([r["k"]/r["ordered"] for r in rows]))
    print(*key, len(rows), len(rows)//len(expected), round(median(r["k"] for r in rows),1), *ratios)

    if key[1]==4096:
        # Each block uses each position once. Count immediate
        # predecessors within rounds, with None for the first arm.
        lead = Counter()
        for r in rows:
            prior = None
            for arm in r:
                lead[prior,arm] += 1
                prior = arm
        n = len(expected)
        freq = [lead[a,b] for a in expected for b in expected if a!=b]
        print("  distinct-arm predecessor counts (min/max)", min(freq), max(freq))
        for tag in ["rust","calls","same"]:
            block = [median(trials[i]["k"]/trials[i][tag] for i in range(k,k+n))
                     for k in range(1,len(rows)+1,n)]
            print("  K/"+tag,"range of block medians",round(min(block),3),round(max(block),3))
