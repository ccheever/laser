"""Fixed positions, jointly resampled trial IDs across positions. Primary work only."""
import csv
from random import Random
from statistics import median
import measure as m


def block(path, arms, targets):
    raw={}
    with (m.HERE/path/"samples.csv").open() as f:
        for r in csv.DictReader(f):
            if r["reads"]=="64":
                key=(r["order"],int(r["width"]),int(r["link"]),int(r["trial"]),r["arm"])
                raw.setdefault(key,[]).append(float(r["ns"]))
    assert all(len(v)==2 for v in raw.values())
    for w,h in m.SIZES:
        for order in m.ORDERS:
            for a in arms:
                for b in targets:
                    def ratio(i,j):
                        s=(order,w,i,j)
                        return sum(raw[s+(a,)])/sum(raw[s+(b,)])
                    p=[[ratio(i,j) for j in m.TRIALS] for i in m.PLACES]
                    rng=Random(137)
                    def draw():
                        ids=rng.choices(m.TRIALS,k=len(m.TRIALS))
                        return median(median(row[j] for j in ids) for row in p)
                    bs=sorted(draw() for _ in range(4000))
                    pos=list(map(median,p))
                    print(path,w,h,order,a+"/"+b,"positions %.4f..%.4f joint [%.4f,%.4f]" %
                          (min(pos),max(pos),bs[99],bs[3899]))


if __name__=="__main__":
    block(".",["fern"],["expert","tuned","repeat"])
    block("apple",["fern"],["expert","tuned"])
    block("diagnostic",["four","eight"],["paired","tuned"])
