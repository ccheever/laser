"""Paired rounds of speed.py's workloads: pairs.py ROUNDS OLD NEW [CONTROL]. The middle of new/old over all rounds, with an interval from 2,000 resamples, and the same for a second copy of the old one."""
import random, statistics, sys, time
from check import load
from speed import texts
rounds, *paths = sys.argv[1:]
runs = {p: load(p) for p in paths}
r, every = random.Random(1), {p: [] for p in paths[1:]}
def middle(xs):
    b = sorted(statistics.median(r.choices(xs, k=len(xs))) for _ in range(2000))
    return f"{100 * (statistics.median(xs) - 1):+.1f} % ({100 * (b[50] - 1):+.1f} to {100 * (b[1949] - 1):+.1f})"
for name, text in texts().items():
    got = {p: [] for p in paths[1:]}
    for k in range(int(rounds)):
        t, answers = {}, set()
        for p in r.sample(paths, len(paths)):
            a = time.process_time(); x = runs[p](text, 1 << 27); t[p] = time.process_time() - a; answers.add(hash(x))
        assert len(answers) == 1, "they do not agree"
        for p in paths[1:]: got[p].append(t[p] / t[paths[0]]); every[p].append(t[p] / t[paths[0]])
    print(f"{name:10}", " | ".join(f"{p} {middle(got[p])}" for p in paths[1:]), flush=True)
print(f"{'all':10}", " | ".join(f"{p} {middle(every[p])}" for p in paths[1:]))
