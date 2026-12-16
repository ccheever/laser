"""Validate the exact reviewed mutation inputs and the two small providers."""
import csv
import hashlib
import json
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def audit(folder):
    files = ['join.list', 'oracle/layout.py', 'oracle/layout.lsrk', 'oracle/layout.jsonl']
    files.extend(['oracle/inspector.py', 'oracle/inspector.lsrk', 'oracle/inspector.jsonl', 'oracle/clearance.py'])
    digests = {name: digest(Path(name)) for name in files}
    survivors = set()
    with Path('mutation-survivors.tsv').open() as stream:
        for row in csv.DictReader(stream, delimiter='\t'):
            assert row['reason'].strip()
            survivors.add(tuple(row[col] for col in ['file', 'line', 'was', 'became']))
    observed = set()
    results = {}
    for entry in Path('join.list').read_text().splitlines():
        p = Path(entry)
        lines = p.read_text().splitlines()
        table = folder / (p.stem + '.tsv')
        with table.open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
        assert rows, entry
        for row in rows:
            assert row['file'] == entry and row['source'] == lines[int(row['line'])-1].strip()
            assert row['result'] in ('refused', 'SURVIVED'), row
            if row['result'] == 'SURVIVED':
                observed.add(tuple(row[col] for col in ['file', 'line', 'was', 'became']))
        results[entry] = dict(source=digest(p), table=digest(table), seeded=len(rows),
                              refused=sum(row['result']=='refused' for row in rows))
    assert observed == survivors, sorted(observed ^ survivors)
    return dict(inputs=digests, files=results)


def check():
    current = audit(Path('oracle/mutations'))
    assert current == json.loads(Path('oracle/mutations.json').read_text())
    return current


if __name__ == '__main__':
    import sys
    print(json.dumps(audit(Path(sys.argv[1])), indent=2))
