"""Verify retained campaigns without treating historical pins as current runs."""
import csv
import hashlib
import json
from pathlib import Path
import os
import sys


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read(path):
    with open(path) as stream:
        return list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))


def snapshot(pin):
    files = set(Path('vendor').rglob('*.lsrk')) | set(Path('.').glob('*.lsrk'))
    files.update(Path(p) for p in ('order', 'join.py', '../shared.lsrk', '../shared/oracle/stage_bake.py',
                                  'mutation-survivors.tsv', 'oracle/mutation-files.tsv'))
    files.update(Path('../shared')/(name+'.lsrk') for name in
                 'layout_frames tree_builder view_sites bake_eval bake_frames bake_scope baked_session bake_memo bake_catalog builder_ops'.split())
    files.update(Path('oracle')/p for p in
                 'audit.sh campaign.sh fast.py stage.py proofs.py wasm.js vectors.tsv index_tests.lsrk index_export.lsrk limits.lsrk limits.py limits.c recheck.py'.split())
    records = read('oracle/mutation-files.tsv')
    names = {f.stem for f in Path('.').glob('*.lsrk')}
    assert names == {Path(r['file']).stem for r in records} and len(records)==len(names)
    counts = {}
    for r in records:
        name = r['file']
        assert digest(name) == r['sha256'], name
        files.update([Path(r['seeds']),Path(r['recheck'])])
        rows = [x for x in read(r['seeds']) if x['file']==name]
        trials, refused, wasm, native, equivalent = [int(r[k]) for k in
            ('trials','initial_refusals','wasm_recheck_refusals','native_refusals','equivalent')]
        assert trials == len(rows) == refused+wasm+native+equivalent, name
        assert refused == sum(x['result']=='refused' for x in rows), name
        assert 0 < trials <= 40 and len(r['compiler_pin']) == 40
        bucket = counts.setdefault(r['compiler_pin'], dict(files=0, trials=0, refused=0, equivalent=0))
        bucket['files'] += 1
        bucket['trials'] += trials
        bucket['refused'] += refused+wasm+native
        bucket['equivalent'] += equivalent
    return dict(check_pin=pin, records_by_pin=counts, inputs={str(p):digest(p) for p in sorted(files)})


def verify(pin):
    recorded = json.loads(Path('oracle/mutation-inputs.json').read_text())
    actual = snapshot(pin)
    changes = [p for p,h in actual['inputs'].items() if recorded['inputs'].get(p)!=h]
    assert actual==recorded, (changes, pin, recorded['check_pin'])
    return dict(manifest=digest('oracle/mutation-inputs.json'), records_by_pin=actual['records_by_pin'])


if __name__=='__main__':
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    if sys.argv[1:]==['record']:
        Path('oracle/mutation-inputs.json').write_text(json.dumps(snapshot(pin), indent=2)+'\n')
    print(verify(pin))
