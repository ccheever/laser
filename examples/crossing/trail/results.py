"""Regenerate the block intervals and controls for LLP 0046.048."""
from collections import defaultdict
import csv
import gzip
from pathlib import Path
import random
from statistics import median
import sys

from trial import ARMS, BLOCKS, LAYOUTS, ORDERS, TRIALS

REPS = {17:3072,257:256,4096:16}
FAMILIES = ("append","pairs","irregular","stop")


def read(path):
    times=defaultdict(dict)
    seeds={}
    with gzip.open(path,"rt") as stream:
        for i,r in enumerate(csv.DictReader(stream)):
            b,p,t,seed,n,f,full,sweep,reps,ns=(int(r[k]) for k in
                ("block","place","trial","seed","n","family","full","pass","reps","ns"))
            tag,order=r["arm"],r["order"]
            assert b in BLOCKS and (order,p) in LAYOUTS and t in TRIALS and 0<seed<2**32
            assert seeds.setdefault((b,t),seed)==seed and ns>0
            job=(i//12+t)%24
            assert (n,f,full)==(tuple(REPS)[job//8],(job//2)%4,job%2)
            assert reps==REPS[n] and sweep==(i//6)%2
            assert tag==ARMS[(t+(5-i%6 if sweep else i%6))%6]
            group=times[n,f,full,order,b,p,t]
            assert (tag,sweep) not in group
            group[tag,sweep]=ns
    assert len(times)==len(REPS)*len(FAMILIES)*2*len(LAYOUTS)*len(BLOCKS)*len(TRIALS)
    for key,group in times.items():
        assert len(group)==12
        times[key]={tag:group[tag,0]+group[tag,1] for tag in ARMS}
    return times


def stats(data):
    # Use one set of draws for every contrast. Do not pool code orders.
    rng=random.Random(910054)
    draws=[rng.choices(BLOCKS,k=len(BLOCKS)) for _ in range(4000)]
    for n in REPS:
        for i,family in enumerate(FAMILIES):
            for full in (1,0):
                for order in ORDERS:
                    rows=[[[data[n,i,full,order,b,p,t] for t in TRIALS] for p in range(2)] for b in BLOCKS]
                    for a,c in (("elm","rain"),("elm","gale"),("elm","gold"),("elm","repeat"),
                                ("repeat","elm"),("extra","elm"),("rain","gold"),("gale","gold")):
                        places=[[median(r[a]/r[c] for r in trials) for trials in group] for group in rows]
                        blocks=list(map(median,places))
                        limits=sorted(median(blocks[j] for j in ids) for ids in draws)
                        def avg(tag):
                            return median(r[tag] for group in rows for trials in group
                                          for r in trials)/(2*REPS[n])
                        yield (n,family,full,order,a,c,avg(a),avg(c),median(blocks),
                               limits[99],limits[3899],*map(median,zip(*places)),
                               REPS[n]+(REPS[n]//4 if a=="extra" else 0),REPS[n])


def report(path):
    rows=list(stats(read(path)))
    out=csv.writer(sys.stdout,lineterminator="\n")
    out.writerow("n,family,full,order,arm,ref,ns,ref_ns,ratio,lo,hi,place0,place1,actual_reps,ref_reps".split(","))
    for row in rows:
        out.writerow([*row[:6],*(f"{x:.7f}" for x in row[6:-2]),*row[-2:]])
    pairs=[r for r in rows if r[2] and "repeat" in r[4:6]]
    planted=[r for r in rows if r[2] and r[4]=="extra"]
    misses=[r[:6] for r in pairs if r[10]>1.05]+[r[:6] for r in planted if r[9]<=1.05]
    print("largest duplicate upper",max(r[10] for r in pairs),"minimum planted lower",
          min(r[9] for r in planted),"misses",misses,file=sys.stderr)


if __name__=="__main__":
    if not __debug__:
        raise ValueError("run with assertions enabled")
    report(Path(sys.argv[1]))
