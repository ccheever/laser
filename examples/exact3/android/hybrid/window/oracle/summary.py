"""Paired changes within each rotated round. Percentiles use inclusive ranks."""
import csv
from pathlib import Path
from statistics import median, quantiles

samples={}
with Path(__file__).with_name('bench.tsv').open() as f:
    for row in csv.DictReader(f,delimiter='\t'):
        arm=samples.setdefault(row['workload'],{}).setdefault(row['arm'],{})
        arm[row['round']]=tuple(int(row[c]) for c in ('ns','calls','checksum','allocs_per_four','bytes_per_four'))
for case,arms in samples.items():
    ref=arms["rust"]
    for arm,rows in arms.items():
        assert rows.keys()==ref.keys()
        assert all(v[1:3]==ref[i][1:3] for i,v in rows.items())
        speed=median(v[0]/v[1] for v in rows.values())
        paired=[100*(v[0]/ref[i][0]-1) for i,v in rows.items()]
        print(case,arm,len(rows),round(speed,2),[round(q,2) for q in quantiles(paired,n=4,method="inclusive")],set(v[3:] for v in rows.values()))
