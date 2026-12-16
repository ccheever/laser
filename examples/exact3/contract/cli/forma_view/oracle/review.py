"""Keep each implementation and its sampled mutation evidence together."""
import csv
from pathlib import Path as P
from sweep import sweep

def audit():
    modules=[P(f).stem for f in P('sources.txt').read_text().splitlines()
             if 'fn ' in P(f).read_text()]
    results={}
    alive=set()
    for name in modules:
        sweep(name)
        path=P('oracle/mutations')/(name+'.tsv')
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert len(rows)==40
        assert all(r['result'] in ('refused','SURVIVED') for r in rows)
        refused=sum(r['result']=='refused' for r in rows)
        results[name]=dict(seeded=len(rows),refused=refused,survived=len(rows)-refused)
        for row in rows:
            if row['result']=='SURVIVED':
                alive.add(tuple(row[k] for k in ('file','line','was','became')))
    notes=list(csv.reader(P('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    documented={tuple(r[:4]) for r in notes if len(r)==5 and r[4]}
    assert documented==alive,(alive-documented,documented-alive)
    return dict(command="kmutate NAME.lsrk --root . --max 40 --jobs 2 --run 'python3 -B oracle/sweep.py run NAME' --out oracle/mutations/NAME.tsv",
                modules=results,seeded=40*len(modules),refused=sum(r['refused'] for r in results.values()),
                survivors=sum(r['survived'] for r in results.values()),review='mutation-survivors.tsv')
