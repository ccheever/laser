"""Check the exact sampled faults. A timeout is never a refusal."""
import os,csv
from pathlib import Path
group=Path(os.environ['group'])
def rows(path):
    with path.open() as f:
        yield from csv.DictReader(f,delimiter='\t')
def signature(row):
    return tuple(row[k] for k in ['file','line','was','became'])
def audit():
    accepted={signature(r):r['reason'] for r in rows(group/'mutation-survivors.tsv')}
    faults=[]
    for name in (group/'sources.txt').read_text().split():
        changes=list(rows(Path('mutations')/(name+'.tsv')))
        assert len(changes)==2 and any(r['result']=='refused' for r in changes),name
        for r in changes:
            assert r['file']==name and r['result'] in ('refused','SURVIVED'),r
            if r['result']=='SURVIVED':assert accepted.get(signature(r)),r
            faults.append({k:r[k] for k in ['file','line','was','became','result']})
    return faults
if __name__=='__main__':
    faults=audit()
    print(len(faults),'sampled,',sum(r['result']=='refused' for r in faults),'refused')
