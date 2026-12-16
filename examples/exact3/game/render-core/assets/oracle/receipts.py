"""Verify input hashes and account for each accepted single edit."""
import csv
import json
import sys
from sweep import assets, cases, run

oracle = assets/'oracle'
records = []
fields = ['file','line','was','became','result']
for name in cases:
    run(name,False)
    lines=(assets/(name+'.lsrk')).read_text().splitlines()
    with (oracle/'sweeps'/(name+'.tsv')).open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            assert row['result'] in ('refused','SURVIVED')
            assert row['file']==name+'.lsrk'
            assert row['was'] in lines[int(row['line'])-1]
            row['file']='assets/'+row['file']
            records.append([row[key] for key in fields])
    expected={'catalog':35}.get(name,40)
    assert sum(record[0]=='assets/'+name+'.lsrk' for record in records)==expected,name
header=fields+['reason']
def read(path):
    with path.open() as f:
        rows=list(csv.reader(f,delimiter='\t'))
    assert rows[0]==header
    return rows[1:]
accepted=read(assets/'mutation-survivors.tsv')
assert all(r[-1] and r[-1]!='-' for r in accepted)
assert sorted(r[:-1] for r in accepted)==sorted(r for r in records if r[-1]=='SURVIVED')
reasons={tuple(r[:-1]):r[-1] for r in accepted}
all_rows=[r+[reasons.get(tuple(r),'-')] for r in records]
if sys.argv[1:]==['record']:
    with (oracle/'kmutate.tsv').open('w') as f:
        csv.writer(f,delimiter='\t',lineterminator='\n').writerows([header]+all_rows)
assert read(oracle/'kmutate.tsv')==all_rows
if not sys.argv[1:]:
    path=assets/'evidence.json'
    data=json.loads(path.read_text())
    data['mutations']=dict(command='python3 oracle/sweep.py '+' '.join(cases),
        receipts='oracle/sweeps',sampled=len(records),refused=len(records)-len(accepted),
        equivalent=len(accepted),reasons='mutation-survivors.tsv')
    path.write_text(json.dumps(data,indent=2)+'\n')
