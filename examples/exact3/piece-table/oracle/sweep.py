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
    recheck = []
    with Path('mutation-survivors.tsv').open() as f:
        equiv = {(r['file'],r['line'],r['was'],r['became']): r['reason']
                 for r in csv.DictReader(f,delimiter='\t')}
    reasons = {}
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
            if r['result'] == 'SURVIVED':
                key = (name,r['line'],r['was'],r['became'])
                if key in equiv:
                    reasons[' '.join(key)] = equiv[key]
                else:
                    recheck.append((name,r))
        counts = Counter(r['result'] for r in rows)
        assert set(counts) <= {'refused','timeout','SURVIVED'}
        runs[name] = dict(result_sha256=digest(sheet), seeded=len(rows), outcomes=counts,
                          command=f"kmutate {name} --root . --fast 'bash oracle/fault.sh {sheet.stem}' "
                                  "--run 'bash oracle/fault.sh' --max 40 --jobs 2 --timeout 80")
    named = {name: digest(base/name) for name in ['mutate.py','mutations.tsv']}
    data = dict(compiler_pin=pin, inputs=sources, named=named, runs=runs, equivalent=reasons)
    if recheck:
        record = sys.argv[1:] == ['--record']
        data['follow_up'] = {str(p): digest(p) for p in (base/'followup.py',cache/'witness.lsrk',cache/'errors.rs')}
        if not record:
            saved = json.loads(records.read_text())
            data['refused_again'] = saved.get('refused_again', {})
            if saved != data or len(data['refused_again']) != len(recheck):
                raise SystemExit('Stale follow-up evidence')
        sys.dont_write_bytecode = True
        import followup
        tests = followup.run(cache,recheck,record)
        if record:
            assert len(tests) == len(recheck)
            data['refused_again'] = tests
    return data


value = manifest()
if sys.argv[1:] == ['--record']:
    records.write_text(json.dumps(value, sort_keys=True, indent=2)+'\n')
if value != json.loads(records.read_text()):
    raise SystemExit('Mutation evidence does not match the compiler, replay inputs or sample')
print('Verified mutation inputs and results for', ', '.join(value['runs']))
