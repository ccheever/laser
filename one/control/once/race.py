"""Medians of paired ratios, with 95% intervals from 10,000 draws: python3 -B race.py FILE"""
import random, statistics as st, sys
R = {}
for l in open(sys.argv[1]):
    _, w, *t = l.split()
    R.setdefault(w, []).append(tuple(map(int, t)))
rnd = random.Random(1)
def said(xs):
    m = sorted(st.median(rnd.choices(xs, k=len(xs))) for _ in range(10000))
    return f"{st.median(xs):.3f} [{m[250]:.3f}, {m[9749]:.3f}]"
print(f"{'':10} {'S / other':24} {'other again / other':24} S ms (median)")
for w, xs in R.items():
    print(f"{w:10} {said([a / b for a, b, _ in xs]):24} {said([c / b for _, b, c in xs]):24} {st.median(a for a, _, _ in xs) / 1e6:.3f}")
