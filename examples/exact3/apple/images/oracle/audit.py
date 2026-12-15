"""Validate the seeded mutation records against the implementation and the known equivalent edit."""
import csv
from pathlib import Path

def records(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def verify(folder=Path('oracle')):
    key=lambda row:tuple(row[k] for k in ('file','line','was','became'))
    expected={key(row) for row in records(Path('mutation-survivors.tsv')) if row['reason']}
    found=set()
    counts={}
    for src in sorted(Path('.').glob('*.lsrk')):
        if src.name=='types.lsrk': continue
        lines=src.read_text().splitlines()
        rows=records(folder/(src.name+'.tsv'))
        assert len(rows)==(17 if src.name=='owner.lsrk' else 40),src
        for row in rows:
            assert row['file']==src.name and row['source'].strip()==lines[int(row['line'])-1].strip(),row
            if row['result']=='SURVIVED':
                found.add(key(row))
            else:
                assert row['result']=='refused',row
        counts[src.name]=sum(r['result']=='refused' for r in rows)
    assert found==expected,(found,expected)
    return dict(refused=counts,equivalent=len(found))

if __name__=='__main__':
    import sys
    print(verify(Path(sys.argv[1])))
