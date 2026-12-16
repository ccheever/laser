"""Reject stale sweep inputs. Retained historical rows never earn a new pin."""
from pathlib import Path
import csv
import hashlib
import json
import os
import sys

def digest(data):
    return hashlib.sha256(data).hexdigest()

def snapshot():
    paths=sorted(Path('.').glob('*.lsrk'))
    paths+=sorted(p for p in Path('vendor').rglob('*') if p.is_file())
    paths+=[Path('oracle')/p for p in (
        'join.sh','fast.sh','guard.js','wasm.js','whitespace.js','whitespace.txt',
        'loans.lsrk','guards.lsrk','bounds.lsrk','ledger.lsrk','adapter/encode.lsrk',
        'vectors.json.gz','carrier.txt','audit.json','mutate.py','typed.py')]
    paths+=[Path('mutation-sweeps.tsv'),Path('mutation-survivors.tsv')]
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    return {'compiler_pin':pin,'sha256':{str(p):digest(p.read_bytes()) for p in paths}}

def verify():
    manifest=json.loads(Path('oracle/sweeps.json').read_text())
    observed=snapshot()
    assert observed==manifest['replay'], 'sweep inputs or compiler changed'
    rows=list(csv.DictReader(Path('mutation-sweeps.tsv').read_text().splitlines(),delimiter='\t'))
    active=[r for r in rows if r['sample']!='superseded']
    required={p.name for p in Path('.').glob('*.lsrk')}|{'oracle/adapter/encode.lsrk'}
    assert len(active)==len(required) and {r['file'] for r in active}==required
    fresh=[r for r in active if r['sample']=='round3']
    assert {r['file'] for r in fresh}==set(manifest['sample'])
    for r in fresh:
        assert r['compiler_pin']==observed['compiler_pin']
        assert int(r['seeded'])<=40 and int(r['timed_out'])==0
        assert int(r['seeded'])==int(r['initially_refused'])+int(r['later_refused'])+int(r['equivalent'])
    return {'manifest_sha256':digest(Path('oracle/sweeps.json').read_bytes()),
            'latest_files':sorted(r['file'] for r in fresh),
            'retained_files':len(active)-len(fresh),
            **{k:sum(int(r[k]) for r in fresh) for k in
                ['seeded','initially_refused','later_refused','equivalent','timed_out']}}

if __name__=='__main__':
    print(json.dumps(verify(),sort_keys=True))
