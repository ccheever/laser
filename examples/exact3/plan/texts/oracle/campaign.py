"""Compare the deterministic portion of a kmutate run, ignoring elapsed time."""
from collections import Counter
import csv
import hashlib
from pathlib import Path
from replay import src

fields = 'file line class was became result source'.split()


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))


def verify(directory=None):
    results = src/'mutation-results.tsv'
    survivors = src/'mutation-survivors.tsv'
    rows = read(results)
    files = sorted(src.glob('*.lsrk'))
    assert Counter(r['file'] for r in rows) == {'texts/'+f.name: 40 for f in files}
    explanations = read(survivors)
    assert all(r['reason'].strip() for r in explanations)
    def key(row):
        return tuple(row[k] for k in ('file', 'line', 'was', 'became'))
    assert Counter(key(r) for r in rows if r['result']=='SURVIVED') == Counter(map(key, explanations))
    lines = {p.name:p.read_text().splitlines() for p in files}
    for row in rows:
        assert row['result'] in ('refused', 'SURVIVED')
        line = lines[Path(row['file']).name][int(row['line'])-1].strip()
        assert line.startswith(row['source'][:65]), row
    if directory:
        fresh = [r for p in files for r in read(directory/(p.stem+'.tsv'))]
        def normalized(records):
            return Counter(tuple(r[k] for k in fields) for r in records)
        assert normalized(fresh)==normalized(rows), 'kmutate results changed, inspect '+str(directory)
    return dict(results_sha256=hashlib.sha256(results.read_bytes()).hexdigest(),
                reasons_sha256=hashlib.sha256(survivors.read_bytes()).hexdigest(),
                sampled=len(rows), equivalent=len(explanations), reran=bool(directory))
