"""Bind the three Store sweeps to their replay sources and recorded outcomes."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

folder=Path(__file__).resolve().parent
oracle=folder.parents[1]
home=oracle.parent
sys.path.insert(0,str(oracle))
import owned


def outcomes(path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    return [(r['file'],r['line'],r['was'],r['became'],r['result']) for r in rows]


def signature(name):
    # The first sample and the confirmation use the same positions.
    # A new refusal must have a witness in the live test manifest.
    before=outcomes(folder/(name+'.tsv'))
    after=outcomes(folder/'confirmed'/(name+'.tsv'))
    with (oracle/(name+'.tsv')).open() as f:
        fixes={tuple(r.values()) for r in csv.DictReader(f,delimiter='\t')}
    if name=='readers':
        second=outcomes(folder/'readers-before-pressure.tsv')
        changes=[(a,b) for a,b in zip(before,second,strict=True) if a!=b]
        fault=('readers.lsrk','61','false','true')
        if changes!=[(fault+('refused',),fault+('SURVIVED',))]:
            sys.exit('Unexpected difference before meter pressure control')
        before=second
        fixes.add(fault)
    if not before or len(before)>40:
        sys.exit(f'{name} invalid sample size')
    for old,new in zip(before,after,strict=True):
        expected='refused' if old[:4] in fixes else old[4]
        if new[:4]!=old[:4] or new[4]!=expected:
            sys.exit(f'{name} unverified mutation change at {old[1]}')
    paths=[home/'check.sh', Path(__file__), oracle/'wasm.mjs',
           folder/(name+'.tsv'), folder/'confirmed'/(name+'.tsv'),
           oracle/(name+'.tsv'), oracle/(name+'.txt'), oracle/(name+'.lsrk'),
           home/(name+'.lsrk'), *owned.providers(name)]
    paths.extend(sorted(oracle.glob('*.py')))
    paths.extend([oracle/'adapter/receipt.py',oracle/'adapter/artifacts.py'])
    if name=='readers':
        paths.extend([folder/'pressure.py',folder/'readers-before-pressure.tsv',
                      oracle/'table.txt',oracle/'table.lsrk'])
    if name=='copies':
        core=home.parent
        paths.extend([core/'looks/proof.lsrk',core/'looks/rows.lsrk',core/'types.lsrk'])
    h=hashlib.sha256(pin.encode())
    for path in paths:
        h.update(path.name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    h.update(owned.digest(name).encode())
    return h.hexdigest()


pin=(folder/'pin').read_text().strip()
if pin!=os.environ['K_PIN']:
    sys.exit('Store sweep compiler pin changed')
expected={name:signature(name) for name in ('copies','declarations','readers')}
expected['compiler_pin']=pin
expected['seed']=13
manifest=folder/'store.json'
if sys.argv[1:]==['--record']:
    manifest.write_text(json.dumps(expected,indent=2)+'\n')
else:
    saved=json.loads(manifest.read_text())
    for name,value in expected.items():
        if saved.get(name)!=value:
            sys.exit(f'{name} changed since Store sweep')
    print('Store mutation inputs and results match the recorded sweeps.')
