"""Keep real refusals distinct from inspected equivalent mutants."""
import csv
import os
import sys
from pathlib import Path

def read(path):
    with Path(path).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))

def audit(name, path):
    rows=read(path)
    assert len(rows)==40, (path, len(rows))
    notes=read('mutation-survivors.tsv')
    hits=0
    for r in rows:
        assert r['file']==name+'.lsrk'
        source=Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip()
        assert r['source'].strip()==source
        if r['result']=='refused':
            hits+=1
            continue
        assert r['result']=='SURVIVED', r
        assert any(n['file']==r['file'] and n['original'] in source and n['equivalence']
                   and n['original'].replace(r['was'],r['became'],1)==n['changed'] for n in notes), r
    print(name, hits, 'refused,',len(rows)-hits,'equivalent')
    return rows

if __name__=='__main__':
    for name in sys.argv[1:]:
        audit(name,Path(os.environ['TMPDIR'])/(name+'.tsv'))
