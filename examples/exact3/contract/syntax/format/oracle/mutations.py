"""Reject missing results, timeouts and unexplained survivors."""
import csv, sys
from pathlib import Path
group=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1])
def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))
known={(r['file'],r['line'],r['change']) for r in read(group/'mutation-survivors.tsv') if r['equivalence']}
observed=set()
rows=[]
for name in (group/'sources.txt').read_text().splitlines():
    entries=read(out/(name+'.tsv'))
    assert len(entries)==2
    for e in entries:
        assert e['file']==name and e['result'] in ('refused','SURVIVED'),e
        if e['result']=='SURVIVED':
            observed.add((name,e['line'],e['was']+' to '+e['became']))
    rows.extend(entries)
assert observed==known,(observed,known)
with (out/'summary.tsv').open('w') as f:
    writer=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
print(len(rows),'seeded,',len(rows)-len(observed),'refused,',len(observed),'equivalent')
