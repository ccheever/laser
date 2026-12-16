"""Verify the provenance of the bounded, offline kmutate samples."""
import csv
import hashlib
import json
import os
from pathlib import Path

s = Path(os.environ['S'])


def sample(filename):
    inputs = [Path('oracle/seed.py'), Path('oracle/sweeps.py')]
    if filename == 'agent':
        inputs += [Path('shared/runtime.sh'), Path('oracle/native.py'), Path('oracle/seed-stream.py')]
        inputs += [Path(name) for name in (
            'agent.lsrk', 'constants.lsrk', 'receipt.lsrk', 'sha256.lsrk', 'wire.lsrk', 'form.lsrk',
            'snapshot.lsrk', 'evaluate.lsrk', 'bridge.lsrk', 'oracle/requests.lsrk',
            'oracle/boundaries.lsrk', 'oracle/vectors.lsrk')]
        inputs += sorted(Path('tests').glob('*.lsrk'))
    inputs += sorted(Path('vendor/base').glob('*.lsrk'))
    results = Path(f'oracle/{filename}-sweep.tsv')
    inputs.append(results)
    with results.open() as file:
        rows = list(csv.DictReader(file, delimiter='\t'))
    assert 0 < len(rows) <= 40
    assert all(row['file'] == filename+'.lsrk' and row['result'] == 'refused' for row in rows)
    return {
        'compiler_pin': json.loads((s/'tools.json').read_text())['compiler_pin'],
        'refused': len(rows),
        'sha256': {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs},
    }


def verified(filename):
    actual = sample(filename)
    expected = json.loads(Path(f'oracle/{filename}-sweep.json').read_text())
    assert actual == expected, f'{filename}: sweep inputs or compiler changed'
    return actual['refused']
