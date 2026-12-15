"""Preserve kmutate outcomes separately from three-arm differential kills."""
from collections import Counter
import csv
from pathlib import Path

def survey(s):
    with open('mutation-survivors.tsv') as f:
        allowed={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t')}
    total=Counter()
    details={}
    missed=[]
    for src in sorted(Path('.').glob('*.lsrk')):
        with (s/'seeds'/(src.name+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==src.name for r in rows)
        counts=Counter(r['result'] for r in rows)
        details[src.name]=dict(counts)
        total.update(counts)
        for r in rows:
            if r['result']=='refused': continue
            key=(r['file'],r['line'],r['was']+' to '+r['became'])
            known=r['result']=='SURVIVED' and key in allowed
            missed.append(dict(file=key[0],line=int(key[1]),change=key[2],
                               result=r['result'],equivalent=known))
    return dict(command='./check.sh seeds',attempted=sum(total.values()),totals=dict(total),
                files=details,exceptions=missed,
                passed=all(m['equivalent'] for m in missed))
