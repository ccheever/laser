"""@ref LLP 0048.002#measurement-rule — preserve pairs and resample builds."""
from collections import defaultdict
import csv
from pathlib import Path
import random
from statistics import median
import sys


def preserve(path, dest, expected=None):
    trials=defaultdict(dict)
    with path.open() as f:
        next(f)
        for s,o,b,p,n,r,arm,first,reps,a,c in csv.reader(f):
            key=s,o,b,p,n,arm,reps
            assert int(r) not in trials[key]
            trials[key][int(r)]=(first=='true',a,c)
    schedules={s for s,*_ in trials}
    if expected is not None:
        assert len(trials)==expected
    elif schedules=={'side','center'}:
        assert len(trials)==2400
    elif schedules=={'pairwise','split'}:
        assert len(trials)==4400
    else:
        assert len(trials)==5600
    with dest.open('w',newline='') as f:
        out=csv.writer(f,lineterminator='\n')
        out.writerow(['schedule','order','build','process','n','arm','reps','first',
                      *[f'{s}{r}' for r in range(6) for s in ('left','right')]])
        for key in sorted(trials):
            runs=[trials[key][r] for r in range(6)]
            assert all(x[0]==(runs[0][0]^(r%2)) for r,x in enumerate(runs))
            out.writerow([*key,int(runs[0][0]),*[v for x in runs for v in x[1:]]])


def report(path):
    ratios=defaultdict(dict)
    times=defaultdict(list)
    with path.open() as f:
        next(f)
        for schedule,order,build,proc,n,arm,reps,first,*raw in csv.reader(f):
            key=schedule,int(n),arm,order
            a,b=list(map(int,raw[::2])),list(map(int,raw[1::2]))
            r=[x/y for x,y in zip(a,b)]
            ratios[key][4*int(build)+int(proc)]=median(r)
            times[key].append((median(a)/int(reps),median(b)/int(reps),
                               median(r[1-int(first)::2]),median(r[int(first)::2])))
    rand=random.Random(4862)
    def trial():
        return [4*b+rand.randrange(4) for b in rand.choices(range(5),k=5) for _ in range(4)]
    samples=[trial() for _ in range(5000)]
    print('schedule,n,arm,order,ratio,low,high,left_ns,right_ns,left_first,left_last')
    for key,items in sorted(ratios.items()):
        rows=[items[i] for i in range(20)]
        boot=sorted(median([rows[i] for i in indexes]) for indexes in samples)
        stats=median(rows),boot[125],boot[4874],*map(median,zip(*times[key]))
        print(*key,*[f'{x:.4f}' for x in stats],sep=',')


if __name__=='__main__':
    path=Path(sys.argv[1])
    if len(sys.argv)>2:
        preserve(Path(sys.argv[2]),path)
    report(path)
