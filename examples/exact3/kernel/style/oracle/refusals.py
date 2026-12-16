"""Reuse a refusal only for byte-identical complete inputs after a fresh control."""
from pathlib import Path
import hashlib
import json
import os

import sweep_inputs as audit

def inputs(key,work,jobs,arms):
    # Names are relative to the per-run target. Include each complete
    # emitted translation unit, even when its upstream came from a group.
    statement=hashlib.sha256()
    names=[]
    def add(p):
        statement.update(p.name.encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    add(work/('group_control.lsrk' if '/' not in key else key.split('/')[1]+'_control.lsrk'))
    for name,path in jobs:
        names.append(name)
        add(path)
    folder=Path(key)/'oracle' if '/' not in key else Path('oracle')
    scripts=[Path('oracle')/f for f in ['test_report.py','schema.py','focus.py']]
    scripts.extend(folder.glob('*.py') if folder!=Path('oracle') else [])
    scripts.append(folder.parent/'check.sh')
    tests=[folder/'mutations.tsv',*folder.glob('*.txt'),*folder.glob('*.lsrk')]
    # Pin the code that launches the compiler and decides whether it refused
    # a fault. The cache lookup itself does not execute in the refusal path.
    import inspect, writers
    import ast
    # The ledger owner and group readiness flags do not feed laser test.
    # Hash declaration discovery and validation independently of scheduling.
    groups=Path('oracle/groups.py').read_text()
    definitions=[ast.get_source_segment(groups,n) for n in ast.parse(groups).body
                 if getattr(n,'name','') in ('group_paths','declared')]
    assert len(definitions)==2
    check=Path('oracle/check.py').read_text()
    run,=[ast.get_source_segment(check,n) for n in ast.parse(check).body if getattr(n,'name','')=='run']
    return dict(scripts=audit.files(scripts),vectors=audit.files(tests),
                verifier=audit.digest(("".join(definitions)+run+inspect.getsource(writers.refuse)).encode()),
                units=statement.hexdigest(),names=names,arms=arms)

def negative(key,work,jobs,run,laser,arms,stage):
    import writers
    evidence=Path('oracle/refusals.json')
    archive=json.loads(evidence.read_text()) if evidence.exists() else {}
    actual=inputs(key,work,jobs,arms)
    tools=audit.toolchain()
    reused=(os.environ.get('KS_FORCE_FAULTS')!='1' and archive.get('tools')==tools
            and archive.get('sets',{}).get(key)==actual)
    if reused:
        refused=actual['names']
    else:
        refused=writers.refuse(jobs,run,laser,arms)
    assert refused==actual['names'] and refused
    proof=stage.setdefault('seeded_faults',{})
    proof['tools']=tools
    proof.setdefault('sets',{})[key]=actual
    if reused:
        proof.setdefault('verified_from',{})[key]=archive.get('sources',{}).get(key,archive['source'])
    return refused
