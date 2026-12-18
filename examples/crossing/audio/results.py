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


def arms(alt,zero=False,cross=False):
    if cross:
        return ("reed","natural","tuned","willow","expert","local","stores","plain","marker","loop","repeat")
    return ("plain" if zero else "reed","natural","tuned","willow" if alt else "loop","expert","repeat")


def measure(w,identity):
    cross="marker/history.lsrk" in identity
    rng=random.Random(141)
    jobs=[(o,i) for o in ORDERS for i in LINKS]
    for o,i in jobs:
        name=o+str(i)
        assert digest(w/name)==identity[name]
    with (w/"samples.csv").open("x") as out:
        fields=",src,dst,elapsed,reps" if cross else ""
        print("order,link,trial,c,n,kind,start,pass,arm,ns"+fields,file=out)
        for t in rng.sample(list(TRIALS),len(TRIALS)):
            for o,i in rng.sample(jobs,len(jobs)):
                rows=run(w,w/(o+str(i)),str(t)).splitlines()
                assert len(rows)==(264 if cross else 144)
                for line in rows:
                    print(o,i,t,line,sep=",",file=out)
    identity["samples.csv"]=digest(w/"samples.csv")
    (w/"objects.json").write_text(json.dumps(identity,indent=2)+"\n")


def paired(path,names,*,offsets=False):
    samples={}
    with path.open() as f:
        for r in csv.DictReader(f):
            c,n,t=int(r["c"]),int(r["n"]),int(r["trial"])
            key=(r["order"],int(r["link"]),t,c,n,r["kind"])
            assert int(r["start"])==(c-32 if t%2 else 0)
            arm=r["arm"],int(r["pass"])
            if offsets or "marker" in names:
                assert int(r["src"])==4*((t//2)%4) and int(r["dst"])==4*((t//8)%4)
                assert int(r["elapsed"])>=1000000 and int(r["reps"])>0
                counts={"push":(23552,512,512),"clear":(278528,40960,1408),
                        "stream":(10240,448,480),"full":(10240,448,480)}
                assert int(r["reps"])==counts[r["kind"]][SHAPES.index((c,n))]
                steps=1 if r["kind"]=="clear" else {512:16,4096:128,65536:4}[c]
                y=int(r["elapsed"])/(int(r["reps"])*steps)
                assert abs(y-float(r["ns"]))<=0.00000051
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


def report(w,alt,zero,cross):
    names=arms(alt,zero,cross)
    a="willow" if alt and not zero else names[0]
    pairs=[(a,b) for b in names if b not in (a,"repeat")]+[(names[0],"repeat"),("tuned","expert")]
    if cross:
        pairs=[(k,b) for k in ("reed","willow","plain","marker")
               for b in ("natural","tuned","local","expert")]
        pairs.extend([("reed","repeat"),("willow","reed"),("plain","willow"),
                      ("marker","willow"),("local","tuned"),("loop","expert"),
                      ("local","stores"),("stores","tuned"),("willow","stores")])
    if cross:
        with (w/"linked.csv").open() as f:
            code={(r["exe"],r["symbol"]):r["sha256"] for r in csv.DictReader(f)}
        for order in ORDERS:
            for i in LINKS:
                e=order+str(i)
                assert code[e,"_willow_push"]==code[e,"_marker_push"]==code[e,"_plain_push"]
                assert code[e,"_willow_peek"]==code[e,"_plain_peek"]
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
    cross="marker/history.lsrk" in ids
    if cross:
        TRIALS=range(32)
    if args.measure:
        measure(root,ids)
    for filename in ("samples.csv","linked.csv","positions.csv"):
        assert digest(root/filename)==ids[filename]
    report(root,"willow/history.lsrk" in ids,not cross and "plain/history.lsrk" in ids,cross)
