"""Validate the inputs and original results of the focused kmutate runs."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

cache = Path('oracle/round4')
base = Path('oracle')
records = cache/'inputs.json'
pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
# Include exactly the code and test files read by the two replay commands.
inputs = [*Path('.').glob('*.lsrk'), *Path('vendor').rglob('*'),
          *Path('shared-toml').glob('*.lsrk'), *base.glob('private/*.lsrk')]
inputs += [base/name for name in ['vectors','replay.lsrk','env.sh','join.py',
                                   'fault.sh','focus.py','wasm.js']]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def manifest():
    sources = {str(p): digest(p) for p in sorted(inputs) if p.is_file()}
    runs = {}
    for sheet in sorted(cache.glob('*.tsv')):
        with sheet.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        assert 0 < len(rows) <= 40
        names = {r['file'] for r in rows}
        name, = names
        assert Path(name).stem == sheet.stem
        if name not in sources:
            name = 'shared-toml/'+name
        lines = Path(name).read_text().splitlines()
        for r in rows:
            assert r['source'] == lines[int(r['line'])-1].strip(), (name, r['line'])
        counts = Counter(r['result'] for r in rows)
        assert set(counts) <= {'refused','timeout','SURVIVED'}
        runs[name] = dict(result_sha256=digest(sheet), seeded=len(rows), outcomes=counts,
                          command=f"kmutate {name} --root . --fast 'bash oracle/fault.sh {sheet.stem}' "
                                  "--run 'bash oracle/fault.sh' --max 40 --jobs 2 --timeout 80")
    named = {name: digest(base/name) for name in ['mutate.py','mutations.tsv']}
    return dict(compiler_pin=pin, inputs=sources, named=named, runs=runs)


value = manifest()
if sys.argv[1:] == ['--record']:
    records.write_text(json.dumps(value, sort_keys=True, indent=2)+'\n')
if value != json.loads(records.read_text()):
    raise SystemExit('Mutation evidence does not match the compiler, replay inputs or sample')
print('Verified mutation inputs and results for', ', '.join(value['runs']))
