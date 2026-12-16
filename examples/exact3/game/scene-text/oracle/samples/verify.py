"""Check sampled faults without attributing historical runs to changed inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(path):
    sample = json.loads(path.read_text())
    for name, result in sample['results'].items():
        table = path.with_name(name + '.tsv')
        assert digest(table) == result['sha256'], table
        rows = list(csv.DictReader(table.read_text().splitlines(), delimiter='\t'))
        assert len(rows) == result['tried'] <= sample['max_faults']
        assert all(r['file'] == name + '.lsrk' and r['result'] in ('SURVIVED', 'refused') for r in rows)
        assert sum(r['result'] == 'SURVIVED' for r in rows) == result['survived']
    expected = sample['inputs']
    changed = sorted(k for k in expected if current.get(k) != expected[k])
    added = sorted(current.keys() - expected.keys())
    if sample['compiler'] != os.environ['K_PIN']:
        changed.append('compiler')
    state = 'historical' if added or changed else 'inputs match'
    print(path.parent.name, state, 'changed', changed, 'added', added)


files = [Path('modules'), Path('oracle/join.py'), Path('oracle/mutate.py')]
files.extend(map(Path, files[0].read_text().split()))
files.extend(Path('vendor').rglob('*'))
for extension in ('*.lsrk', '*.hex'):
    files.extend(Path('oracle').glob(extension))
current = {str(path): digest(path) for path in files if path.is_file()}
for manifest in sorted(Path('oracle').glob('samples-*/inputs.json')):
    verify(manifest)
