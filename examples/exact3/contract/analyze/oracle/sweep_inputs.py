"""Validate the exact closure read by each new kmutate command."""
import hashlib,json
from pathlib import Path
from projections import shared,extra

def inputs(name,pin):
    if name=='projection':
        files=[s+'.lsrk' for s in shared+extra]
        files+=['oracle/'+s for s in ('projection.js','projection.vec','projections.py','projection_native.py','native.py')]
    elif name=='scope':
        from scopes import deps
        files=[s+'.lsrk' for s in deps]
        files+=['oracle/'+s for s in ('scope.js','scope.vec','scopes.py','native.py')]
    else:
        raise ValueError(name)
    files+= [name+'.lsrk','oracle/'+name+'-sweep.tsv']
    return dict(pin=pin,sha256={f:hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in files})

def confirm(name,pin):
    evidence=json.loads(Path('oracle/'+name+'-inputs.json').read_text())
    assert inputs(name,pin)==evidence, name+' mutation inputs changed'
    rows=Path('oracle/'+name+'-sweep.tsv').read_text().splitlines()[1:]
    assert len(rows)==40
    return dict(total=len(rows),refused=sum(r.split('\t')[5]=='refused' for r in rows),pin=pin)
