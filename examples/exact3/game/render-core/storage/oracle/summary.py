"""Recompute paired elapsed changes and per-process memory from the raw CSV."""
from pathlib import Path
import csv
import sys
import random
from statistics import median

base=Path(__file__).resolve().parent

def interval(rows, numerator, denominator):
    rng=random.Random(401)
    change=[100*(row[numerator]/row[denominator]-1) for row in rows]
    draws=sorted(median(rng.choices(change,k=len(rows))) for _ in range(10000))
    return f'{median(change):+.2f} [{draws[250]:+.2f}, {draws[9749]:+.2f}]'

def summarize(series="windows"):
    arms=['shipping','matched','section','integrated']
    with (base/f'profile-{series}.csv').open() as f:
        profile=list(csv.DictReader(f))
    for workload in ['mirror','order','fragmented','settlement','owners']:
        with (base/(workload+f'-{series}.csv')).open() as f:
            data=list(csv.reader(f))[1:]
        rows=[list(map(int,r[:8])) for r in data]
        assert [r[0] for r in rows]==list(range(21))
        memory=[]
        for arm in arms:
            samples=[r for r in profile if r['workload']==workload and r['arm']==arm]
            assert {int(r['digest']) for r in samples}=={r[7] for r in rows}
            peak,={int(r['peak_rss_bytes']) for r in samples}
            memory.append(peak)
            calls=sum(int(r['calls']) for r in samples)
            assert bool(calls)==(arm in arms[2:])
        print(workload,*[median(r[i] for r in rows) for i in range(2,7)])
        print(' | '.join(interval(rows,i,j) for i,j in [(4,2),(4,3),(5,2),(5,3),(6,2)]))
        print(*memory,calls)

if __name__=='__main__':
    summarize(*sys.argv[1:])
