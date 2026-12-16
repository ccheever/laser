import csv
from pathlib import Path
from collections import Counter

def verify(data,files=None,command=None):
    group=Path(__file__).parent.parent
    files=files or (group/'oracle/baseline.txt').read_text().splitlines()
    assert set(files)==set(data['results'])
    survivors=[]
    totals={}
    for file in files:
        rows=list(csv.DictReader(data['results'][file],delimiter='\t'))
        assert 0<len(rows)<=40
        counts=Counter(r['result'] for r in rows)
        assert not counts.keys()-{'refused','SURVIVED'}
        totals[file]=dict(counts)
        for r in rows:
            if r['result']=='SURVIVED':
                survivors.append((file,r['line'],r['was'],r['became']))
    with (group/'mutation-survivors.tsv').open() as f:
        allowed=[(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip() and r['file'] in files]
    assert sorted(allowed)==sorted(survivors),survivors
    return dict(sha256=data['sha256'],results=totals,command=command or 'kmutate FILE --root . --max 40 --jobs 2 --run "python3 -B mutant.py"')
