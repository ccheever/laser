"""Verify the component sweep against the exact K replay and vendor inputs."""
import csv
import hashlib
import json
from pathlib import Path
import sys

from audit import known
from faults import fixtures, pin, sha

FILE = Path('base/component.lsrk')
REPORT = Path('base/component-audit.json')


def environment():
    from mutation import portable
    inputs = [FILE, Path('oracle/base/vectors.csv'), Path('oracle/base/replay.lsrk'),
              Path('base/oracle/sources.txt')]
    inputs.extend(Path('oracle')/p for p in ('fast.py', 'mutation.py', 'wasm.js', 'test_report.py'))
    replay = portable('base/component')
    return dict(compiler_pin=pin(), vendors=fixtures(), inputs={str(p):sha(p) for p in inputs},
                replay_sha256=hashlib.sha256(replay.encode()).hexdigest())


def verify(data):
    assert data['environment'] == environment(), 'Refresh the component sweep'
    rows = data['edits']
    assert data['jobs'] == 2 and data['seed'] == 1 and len(rows) == 40
    allowed = known()
    source = FILE.read_text().splitlines()
    for row in rows:
        assert row['file'] == str(FILE)
        assert row['source'] == source[int(row['line'])-1].strip() and row['was'] in row['source']
        key = (str(FILE), row['line'], row['was'], row['became'])
        assert row['result'] == 'refused' or (row['result'] == 'SURVIVED' and key in allowed)
    return dict(seeded=len(rows), refused=sum(row['result']=='refused' for row in rows))


def check():
    return dict(verify(json.loads(REPORT.read_text())), audit_sha256=sha(REPORT))


if __name__ == '__main__':
    with Path(sys.argv[1]).open() as f:
        rows = [{k:v for k,v in row.items() if k != 'seconds'} for row in csv.DictReader(f,delimiter='\t')]
    data = dict(environment=environment(), command='./check.sh audit base/component.lsrk',
                jobs=2, seed=1, edits=rows)
    print(verify(data))
    REPORT.write_text(json.dumps(data, indent=2)+'\n')
