"""Replay order-balanced raw comparisons. Never use fit-only rows for qualification."""
from collections import Counter, defaultdict
import csv
import gzip
from math import comb
from pathlib import Path
import random
from statistics import median
import sys

from measure_line import ARMS, ORDERS, TRIALS

SESSIONS = range(20)
RANK = next(j for j in range(1, 21)
            if sum(comb(20, k) for k in range(j, 21)) / 2**20 <= .05 / 108)
SIZES = (17, 257, 4096)


def stops(seeds):
    # Replay the unsigned LCG. Stop at the end of any following zero run.
    for n in SIZES:
        counts = [Counter() for _ in range(3)]
        for (_, t), seed in seeds.items():
            planned = (n, n-3, n//3+2)[t % 3]
            actual = n
            for i in range(n):
                seed = (seed * 1664525 + 1013904223) & 0xffffffff
                if i >= planned and i % 7 and seed >> 26:
                    actual = i
                    break
            counts[t % 3][actual] += 1
        print(n, "committed full/late/early", *(dict(sorted(c.items())) for c in counts))


def read(path):
    times = defaultdict(dict)
    seeds = {}
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt") as f:
        for row in csv.DictReader(f):
            s, p, t, seed, n, full, sweep, reps, ns = (int(row[k]) for k in
                ("session", "link", "trial", "seed", "n", "full", "pass", "reps", "ns"))
            order, tag = row["order"], row["arm"]
            assert s in SESSIONS and p in range(4) and t in TRIALS and order in ORDERS
            assert full in (0, 1) and sweep in (0, 1) and tag in ARMS
            assert seeds.setdefault((s, t), seed) == seed
            assert reps == (8192 if n == 17 and not full else {17:4096, 257:768, 4096:64}[n])
            group = times[s, order, p, t, n, full]
            assert ns > 0 and (tag, sweep) not in group
            group[tag, sweep] = ns / reps
    assert len(times) == 20*2*4*24*3*2
    for key, group in times.items():
        assert len(group) == 12
        times[key] = {tag: (group[tag, 0] + group[tag, 1])/2 for tag in ARMS}
    stops(seeds)
    return times


def summarize(times):
    blocks = {}
    for full in (1, 0):
        for n in SIZES:
            for order in ORDERS:
                print("full" if full else "fits", n, order, "ns/pair of fits plus any queries")
                grid = [[[times[s, order, p, t, n, full] for t in TRIALS]
                         for p in range(4)] for s in SESSIONS]
                print(" ", " ".join(f"{tag}={median(row[tag] for batch in grid for place in batch for row in place):.2f}"
                                    for tag in ARMS))
                for a, b in [("elm", x) for x in ("rain","gale","gold","repeat","extra")] + [
                        ("repeat","elm"), ("gale","gold"), ("rain","gold")]:
                    by_place = [[median(r[a]/r[b] for r in place) for place in batch] for batch in grid]
                    samples = list(map(median, by_place))
                    blocks[full, n, order, a, b] = samples
                    placements = list(map(median, zip(*by_place)))
                    print(f"  {a}/{b} median {median(samples):.4f} upper {sorted(samples)[RANK-1]:.4f}"
                          f" placement medians {min(placements):.4f}..{max(placements):.4f}")
                if full:
                    # Nominal stops. A tie may extend a planned partial line.
                    for b in ("rain", "gale", "gold"):
                        strata = [median(median(median(r["elm"] / r[b] for r in place[k::3])
                                                for place in batch) for batch in grid)
                                  for k in range(3)]
                        print("  full/late/early elm/" + b, *(f"{x:.4f}" for x in strata))
    return blocks


def checks(blocks, calibration):
    upper = lambda samples: sorted(samples)[RANK-1]
    duplicate = max(upper(blocks[1,n,o,a,b]) for n in SIZES for o in ORDERS
                    for a,b in [("elm","repeat"), ("repeat","elm")])
    extra = min(1/upper(blocks[1,n,o,"elm","extra"]) for n in SIZES for o in ORDERS)
    print(f"Worst duplicate upper {duplicate:.5f}, smallest extra-work lower {extra:.5f}")
    ok = duplicate <= 1.05 and extra > 1.05
    if calibration:
        # Each of the first four arms uses the same smoke code, separately linked.
        # Keep all within-session dependencies and resample whole blocks.
        rng = random.Random(48019)
        vectors = [blocks[1,n,o,"elm",tag] for n in SIZES for o in ORDERS
                   for tag in ("rain","gale","gold")]
        passes = 0
        for _ in range(2000):
            for _ in range(3):
                ids = rng.choices(SESSIONS, k=20)
                if any(.90 * upper([v[i] for i in ids]) > 1 for v in vectors):
                    break
            else:
                passes += 1
        print(f"Three-attempt power at 10% faster, smoke resampling {passes/2000:.4f}")
        ok &= passes >= 1800
    print("Instrument checks", "pass" if ok else "diagnostic only")


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("enable assertions")
    path = Path(sys.argv[1])
    checks(summarize(read(path)), path.name.startswith("calibrate."))
