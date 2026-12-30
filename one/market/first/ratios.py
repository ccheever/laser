"""What speed.csv says: ratios.py [FILE], or the one beside this. Processor time against the middle of the four Rust ones in the same round, then over all rounds and kinds. In brackets where 95% of new samples of the rounds lie."""
import csv, math, random, statistics as st, sys
from collections import defaultdict
from pathlib import Path
random.seed(1)
t = defaultdict(dict)
for r in csv.DictReader(open(sys.argv[1] if sys.argv[1:] else Path(__file__).with_name("speed.csv"))):
    t[r["kind"], int(r["round"])][r["library"].split(".")[0]] = float(r["cpu"])
kinds, rounds, libs = list(dict.fromkeys(k for k, _ in t)), sorted({n for _, n in t}), list(next(iter(t.values())))
rust, ours = [x for x in libs if x[0] == "r" and "again" not in x], [x for x in libs if x[0] in "sa" and "again" not in x]
mean = lambda xs: math.exp(st.mean(map(math.log, xs)))
for r in t.values():
    base = mean(r[x] for x in rust)
    r["all S"], r["all Rust"] = mean(r[x] for x in ours) / base, 1.0
    r.update({x: r[x] / base for x in libs})
for x in [*libs, "all S"]:
    say = lambda some: mean(st.median(t[k, n][x] for n in some) for k in kinds)
    more = sorted(say(random.choices(rounds, k=len(rounds))) for _ in range(1000))
    print(f"{x:11} {say(rounds):.3f} [{more[25]:.3f}, {more[974]:.3f}]  " + "  ".join(f"{k} {st.median(t[k, n][x] for n in rounds):.2f}" for k in kinds))
