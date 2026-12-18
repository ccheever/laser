"""Keep forward and reverse passes paired within each process."""
from pathlib import Path
import csv
import math
import random
from statistics import median
import sys

from measure import ORDERS, PLACES, trials

SIZES = ((17,0),(256,0),(1920,0),(17,19),(256,128),(1920,1080))


def interval(rows, a, b):
    samples = [[trial[a]/trial[b] for trial in row] for row in rows]
    rng = random.Random(133)
    boot = sorted(median(median(rng.choices(row,k=len(row)))
                         for row in rng.choices(samples,k=len(samples))) for _ in range(4000))
    return median(map(median,samples)), boot[99], boot[3899]


def report(path):
    records = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            key = (int(row["width"]),int(row["height"]),row["order"],
                   int(row["link"]),int(row["trial"]))
            p = records.setdefault(key, {})
            arm = (row["arm"],int(row["pass"]))
            ns = float(row["ns"])
            assert arm not in p and 0 < ns and math.isfinite(ns)
            p[arm] = ns
    assert len(records)==len(ORDERS)*len(PLACES)*sum(len(trials(h)) for _,h in SIZES)
    for w,h in SIZES:
        controls = ("natural","tuned","expert") if h else ("natural","tuned","expert","raw")
        arms = ("opal","jade","repeat",*controls) + (() if h else ("raw_repeat",))
        def paired(p):
            assert p.keys()=={(a,i) for a in arms for i in (0,1)}
            return {a:(p[a,0]+p[a,1])/2 for a in arms}
        for order in ORDERS:
            rows = [[paired(records[w,h,order,i,j]) for j in trials(h)] for i in PLACES]
            print(w,h,order,"ns",*(a+"="+format(median(p[a] for row in rows for p in row),".2f")
                                      for a in arms))
            pairs = [(a,b) for a in ("opal","jade") for b in controls]
            pairs += [("opal","jade"),("opal","repeat"),("tuned","expert")]
            if not h:
                pairs += [("raw","raw_repeat")]
            for a,b in pairs:
                mid,lo,hi = interval(rows,a,b)
                print(w,h,order,a+"/"+b,f"{mid:.6f} [{lo:.6f}, {hi:.6f}] upper<=1:{hi<=1}")


if __name__=="__main__":
    assert __debug__
    report(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name("samples.csv"))
