"""Check the kmutate sweep against the exact, documented equivalent changes."""
from collections import Counter
from pathlib import Path
import csv, sys
from sweep import planned

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

known=Counter(key(r) for r in read(Path('mutation-survivors.tsv')) if r['reason'].strip())
results=[]
for src in sorted(Path('.').glob('*.lsrk')):
    report=Path(sys.argv[1])/(src.name+'.tsv')
    rows=read(report) if report.stat().st_size else []
    assert len(rows)==planned(src),src
    lines=src.read_text().splitlines()
    for row in rows:
        assert row['file']==src.name and lines[int(row['line'])-1].strip()==row['source'],row
        # A candidate whose check does not finish has not passed it.
        if row['result'] not in ('refused','timeout'):
            assert row['result']=='SURVIVED' and known[key(row)]>0,row
            known[key(row)]-=1
        results.append((*key(row),row['result']))
assert not +known, +known
with (Path(sys.argv[1]).parent/'audit.tsv').open('w') as f:
    print('file','line','was','became','result',sep='\t',file=f)
    for row in results:
        print(*row,sep='\t',file=f)
print('kmutate',len(results),'seeded,',sum(r[-1]!='SURVIVED' for r in results),'refused or timed out')
