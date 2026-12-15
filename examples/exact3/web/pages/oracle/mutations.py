"""Retain the actual outcome. Allow only documented equivalent source edits."""
import csv
import os
from pathlib import Path


def outcomes(path, requested):
    def rows(file):
        with Path(file).open() as f:
            return list(csv.DictReader(f, delimiter='\t'))
    fields = ('file','line','was','became','source')
    allowed = {tuple(r[k] for k in fields):r['reason'] for r in rows('mutation-survivors.tsv')}
    records = rows(Path(os.environ['TMPDIR'])/(path.name+'.tsv'))
    assert len(records)==requested, (path, len(records), requested)
    for r in records:
        assert r['file']==path.name
        if r['result']=='refused':
            continue
        key=tuple(r[k] for k in fields)
        assert r['result']=='SURVIVED' and allowed.get(key),r
        assert path.read_text().splitlines()[int(r['line'])-1].strip()==r['source']
        r['equivalence']=allowed[key]
    return records


if __name__=='__main__':
    import sys
    records=outcomes(Path(sys.argv[1]),int(sys.argv[2]))
    assert int(sys.argv[3])==int(any(r['result']=='SURVIVED' for r in records))
