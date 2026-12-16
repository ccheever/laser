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

# The parser samples are collected by the differential test. A bench-only
# directory may have just the CSVs.
import json
evidence=(Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1])/'evidence.json'
if evidence.exists():
    samples=json.loads(evidence.read_text())['differential']['wide_objects']
    for n in sorted({s['keys'] for s in samples}):
        rows=[s for s in samples if s['keys']==n]
        print(n,'keys,',rows[0]['bytes'],'bytes,',len(rows),'pairs. Median Rust and K ms',
              *(round(statistics.median(r[k] for r in rows)/1e6,4) for k in ['rust_ns','k_ns']))
        ratio(rows,'k_ns','rust_ns')

    terminal=json.loads(evidence.read_text())['differential'].get('terminal_replace')
    if terminal:
        print('terminal replacement',len(terminal),'rounds',terminal[0])
        ratio(terminal,'k_ns','shipping_ns')
        ratio(terminal,'k_ns','direct_ns')
    directory=json.loads(evidence.read_text())['differential'].get('directory',[])
    for width in sorted({r['tickets'] for r in directory}):
        rows=[r for r in directory if r['tickets']==width]
        print('live queries',len(rows),'rounds',rows[0])
        ratio(rows,'k_ns','shipping_ns')
        ratio(rows,'k_ns','paired_ns')

for n in ('1','256'):
    rows=[r for r in read('shared.csv') if r['turns']==n]
    print('retained data',n,'turns',len(rows),'rounds')
    ratio(rows,'k_ns','paired_ns')
    ratio(rows,'k_ns','shipping_ns')
    ratio(rows,'repeat_ns','paired_ns')
