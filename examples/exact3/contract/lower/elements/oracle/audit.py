"""Check the per-file campaigns against the explicit equivalence ledger."""
import csv
from collections import Counter
import campaign

def audit(root,work,parts,tests,source,run):
    sweeps=campaign.sweep(root,work,parts,tests,source,run)
    fields=('file','line','was','became')
    def key(row):
        return tuple(row[k] for k in fields)
    with (root/'mutation-survivors.tsv').open() as f:
        allowed=list(csv.DictReader(f,delimiter='\t'))
    assert all(row['reason'].strip() for row in allowed)
    seen=[]
    result={}
    for file in parts:
        data=sweeps[file]
        rows=data['rows']
        assert len(rows)==40 and all(r['file']==file for r in rows)
        counts=Counter(r['result'] for r in rows)
        assert set(counts)<=set(['refused','SURVIVED']), (file,counts)
        seen.extend(key(r) for r in rows if r['result']=='SURVIVED')
        result[file]=dict(compiler=data['compiler'],inputs=data['hash'],seeded=len(rows),refused=counts['refused'],equivalent=counts['SURVIVED'])
    assert Counter(map(key,allowed))==Counter(seen),seen
    return dict(command="kmutate FILE --root . --fast 'python3 -B oracle/mutate.py FILE FIRST_TEST' --run 'python3 -B oracle/mutate.py FILE TESTS' --max 40 --jobs 2 --timeout 30 --out $WORK/STEM.tsv",
                results=result,seeded=sum(r['seeded'] for r in result.values()),refused=sum(r['refused'] for r in result.values()),equivalent=len(seen))
