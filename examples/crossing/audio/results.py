"""Collect or replay paired measurements. --measure requires a fresh build."""
import argparse
import csv
import json
from math import isfinite
from pathlib import Path
import random
from statistics import median
import sys

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"pyramid"))
from measure import run, digest, interval

ORDERS=("first","last")
LINKS,TRIALS=range(4),range(24)
SHAPES=((512,96),(4096,480),(65536,16384))
KINDS=("stream","full","push","clear")


def arms(alt,zero=False):
    return ("plain" if zero else "reed","natural","tuned","willow" if alt else "loop","expert","repeat")


def measure(w,identity):
    rng=random.Random(141)
    jobs=[(o,i) for o in ORDERS for i in LINKS]
    for o,i in jobs:
        name=o+str(i)
        assert digest(w/name)==identity[name]
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,c,n,kind,start,pass,arm,ns",file=out)
        for t in rng.sample(list(TRIALS),len(TRIALS)):
            for o,i in rng.sample(jobs,len(jobs)):
                rows=run(w,w/(o+str(i)),str(t)).splitlines()
                assert len(rows)==144
                for line in rows:
                    print(o,i,t,line,sep=",",file=out)
    identity["samples.csv"]=digest(w/"samples.csv")
    (w/"objects.json").write_text(json.dumps(identity,indent=2)+"\n")


def paired(path,names):
    samples={}
    with path.open() as f:
        for r in csv.DictReader(f):
            c,n,t=int(r["c"]),int(r["n"]),int(r["trial"])
            key=(r["order"],int(r["link"]),t,c,n,r["kind"])
            assert int(r["start"])==(c-32 if t%2 else 0)
            arm=r["arm"],int(r["pass"])
            group=samples.setdefault(key,{})
            x=float(r["ns"])
            assert isfinite(x) and x>0 and arm not in group
            group[arm]=x
    assert len(samples)==len(ORDERS)*len(LINKS)*len(TRIALS)*len(SHAPES)*len(KINDS)
    for key,row in samples.items():
        assert row.keys()=={(a,p) for a in names for p in (0,1)}
        samples[key]={a:(row[a,0]+row[a,1])/2 for a in names}
    return samples


def joint(rows):
    # Preserve one trial's inputs and scheduling across all four positions.
    rng=random.Random(141)
    def draw():
        ids=rng.choices(TRIALS,k=len(TRIALS))
        return median(median(pos[j] for j in ids) for pos in rows)
    values=sorted(draw() for _ in range(4000))
    return values[99],values[3899]


def report(w,alt,zero):
    names=arms(alt,zero)
    a="willow" if alt and not zero else names[0]
    pairs=[(a,b) for b in names if b not in (a,"repeat")]+[(names[0],"repeat"),("tuned","expert")]
    data=paired(w/"samples.csv",names)
    for kind in KINDS:
        for c,n in SHAPES:
            for o in ORDERS:
                rows=[[data[o,i,t,c,n,kind] for t in TRIALS] for i in LINKS]
                print(kind,c,n,o,"ns",*(b+"=%.3f"%median(r[b] for p in rows for r in p) for b in names))
                for first,b in pairs:
                    ratios=[[r[first]/r[b] for r in p] for p in rows]
                    mid,lo,hi=interval(ratios)
                    detail=""
                    if kind in ("stream","full"):
                        l,h=joint(ratios)
                        detail=f" joint [{l:.5f},{h:.5f}]"
                    print(kind,c,n,o,first+"/"+b,f"{mid:.5f} [{lo:.5f},{hi:.5f}]"+detail)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work",type=Path)
    parser.add_argument("--measure",action="store_true")
    args=parser.parse_args()
    if not __debug__:
        raise RuntimeError("Assertions required")
    root=args.work.resolve()
    ids=json.loads((root/"objects.json").read_text())
    if args.measure:
        measure(root,ids)
    for filename in ("samples.csv","linked.csv","positions.csv"):
        assert digest(root/filename)==ids[filename]
    report(root,"willow/history.lsrk" in ids,"plain/history.lsrk" in ids)
