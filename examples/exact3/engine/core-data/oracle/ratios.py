"""Summarize retained pairing, including same-build noise and memory."""
import csv, random, statistics, sys
from pathlib import Path

def ratio(rows,a,b):
    samples=[int(row[a])/int(row[b]) for row in rows]
    rng=random.Random(42)
    bootstrap=sorted(statistics.median(rng.choices(samples,k=len(samples))) for _ in range(10000))
    print(a,b,'median, bootstrap 95%, min, max',*(round(x,3) for x in [
        statistics.median(samples),bootstrap[249],bootstrap[9749],min(samples),max(samples)]))

def read(file):
    path=Path(__file__).with_name(file)
    if len(sys.argv)>1 and file!='clock-first.csv': path=Path(sys.argv[1])/file
    with path.open() as f:
        return list(csv.DictReader(f))

for file in ['clock-first.csv','bench.csv']:
    rows=read(file)
    print(file, len(rows), 'rounds, entry bytes',rows[0]['entry_bytes'])
    ratio(rows,'k_ns','rust_ns')
    ratio(rows,'repeat_ns','rust_ns')
for size in ['64','4096']:
    rows=[r for r in read('tree.csv') if r['rows']==size]
    print(size,'leaves',len(rows),'rounds, shipping, paired, K bytes',
          *(rows[0][k+'_bytes'] for k in ['shipping','paired','k']))
    ratio(rows,'k_ns','shipping_ns')
    ratio(rows,'k_ns','paired_ns')
    ratio(rows,'repeat_ns','paired_ns')
