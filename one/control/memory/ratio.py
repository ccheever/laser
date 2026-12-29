"""ratio.py TIMES NAME NAME: each way against the first one, as the median of the rounds, with 95% from 2,000 draws."""
import random, statistics as s, sys
r = {}
for l in open(sys.argv[1]):
    _, w, *t = l.split(); r.setdefault(w, []).append([int(x) for x in t])
g = random.Random(1)
def say(xs):
    b = sorted(s.median(g.choices(xs, k=len(xs))) for _ in range(2000)); return f"{s.median(xs):.3f} [{b[50]:.3f}, {b[1949]:.3f}]"
for w, rows in r.items():
    print(f"{w:12} base {s.median(x[0] for x in rows)/1e6:8.3f} ms", *(f"| {n} {say([x[i] / x[0] for x in rows])}" for i, n in enumerate(sys.argv[2:], 1)))
