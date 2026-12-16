"""Bind the sampled mutations to their actual fixed-vector replay inputs."""
from collections import Counter
import csv
from hashlib import sha256
import json
from pathlib import Path
import re

from schema import imported_owner
from trace import join

HERE = Path('window_cases/oracle')


def hashes():
    files = [HERE / name for name in (
        'replay.lsrk', 'fault_check.py', 'frames.py', 'corpus.py', 'observe.py',
        'keyed.rs', 'windows.rs', 'cases.z', 'plans.z', 'keyed.z', 'mutations.tsv')]
    files += [Path('oracle', name) for name in ('trace.py', 'schema.py', 'parity_report.py')]
    files += [Path('types.lsrk'), HERE.parent / 'mutation-survivors.tsv']
    for folder in ('index', 'vendor/base', 'lists/vendor/base'):
        files.extend(Path(folder).rglob('*.lsrk'))
    values = {str(f): sha256(f.read_bytes()).hexdigest() for f in sorted(files)}
    values['joined_index'] = sha256(imported_owner(join()).encode()).hexdigest()
    return values


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def validate(identity):
    path = HERE / 'sweep.json'
    data = json.loads(path.read_text())
    for name in ['compiler', 'exact3']:
        if data[name] != identity[name]:
            raise ValueError(f'wrong sweep pin for {name}')
    current = hashes()
    stale = [p for p in set(current) | set(data['sha256']) if current.get(p) != data['sha256'].get(p)]
    if stale:
        raise ValueError(f'stale window mutation sweep inputs {sorted(stale)}')
    trials = table(HERE / 'mutations.tsv')
    reasons = table(HERE.parent / 'mutation-survivors.tsv')
    result = Counter(t['result'] for t in trials)
    assert len(trials) == 40 and result == data['final']
    assert set(result) <= {'refused', 'SURVIVED'}
    assert data['exit'] == int(bool(result['SURVIVED']))
    key = lambda t: (t['file'], t['line'], t['was'], t['became'])
    assert Counter(map(key, reasons)) == Counter(key(t) for t in trials if t['result'] == 'SURVIVED')
    assert all(t['reason'].strip() for t in reasons)
    assert all(t['file'] == str(HERE / 'replay.lsrk') for t in trials)
    assert re.fullmatch('[a-f0-9]{64}', data['compiler_sha256'])
    return dict(sha256=sha256(path.read_bytes()).hexdigest(), files=len(current)-1,
                compiler=data['compiler'], joined_index=current['joined_index'], results=result)
