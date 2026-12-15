"""Validate committed and newly executed kmutate samples."""
import csv
from collections import Counter
from join import parts, src

def read_rows(path):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def check(rows, stems, exact=True):
    reasons=read_rows(src/'mutation-survivors.tsv')
    assert len({key(r) for r in reasons if r['reason'].strip()})==len(reasons)
    for r in reasons:
        line=(src/r['file']).read_text().splitlines()[int(r['line'])-1]
        assert r['was'] in line, r
    known={key(r) for r in reasons if r['campaign']=='kmutate'}
    files={stem+'.lsrk':(src/(stem+'.lsrk')).read_text().splitlines() for stem in stems}
    assert set(r['file'] for r in rows)==set(files)
    for r in rows:
        k=key(r)
        assert 1<=int(r['line'])<=len(files[r['file']]), k
        assert files[r['file']][int(r['line'])-1].strip()==r['source'], k
        if r['result']=='refused':continue
        if r['result']!='SURVIVED' or k not in known:
            raise ValueError(f'Unresolved mutation {k} ({r["result"]})')
    if exact:
        assert known=={key(r) for r in rows if r['result']=='SURVIVED'}
    counts=Counter(r['result'] for r in rows)
    return dict(files=len(files),seeded=len(rows),refused=counts['refused'],equivalent=counts['SURVIVED'])

def sample(fresh=None):
    rows=read_rows(src/'oracle/kmutate.tsv')
    if fresh is not None:
        actual=read_rows(fresh)
        # Elapsed seconds depend on the machine. Seeds and outcomes must match.
        def outcomes(items):
            return Counter((key(r),r['class'],r['result'],r['source']) for r in items)
        assert outcomes(actual)==outcomes(rows), 'kmutate results differ from the committed sample'
        rows=actual
    return check(rows,parts)
