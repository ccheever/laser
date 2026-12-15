"""Incremental joined check. Only reuse successful, identical compiler inputs."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess as sp
import sys
import tempfile
from combined import groups, stage
from records import probe
from seams import probe_shared

def signature(path, seen):
    if path.name in seen:
        return
    seen[path.name]=hashlib.sha256(path.read_bytes()).hexdigest()
    for module in re.findall(r'^from "([^"]+)" import ',path.read_text(),re.M):
        signature(path.parent/module,seen)

def check(name):
    pin=os.environ['K_PIN']
    assert Path('shared',name+'_tests.lsrk').is_file()
    cache=Path(os.environ['TMPDIR'])/'dt-joined-cache'
    cache.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        dest=Path(work)
        path=stage(dest,groups(),{})
        sources={}
        signature(path,sources)
        options=[pin,os.environ['LASER'],os.environ['LASER_LEAN_CHECK'],sources,'release','lean']
        key=hashlib.sha256(json.dumps(options,sort_keys=True).encode()).hexdigest()
        entry=cache/key
        if entry.exists():
            joined=json.loads(entry.read_text())
        else:
            joined={'imports':probe(dest)['tests']}
            for target,flags in [('native',['--static-lib',dest/'libcombined.a']),
                                 ('wasm32',['--target=wasm32','-o',dest/'combined.wasm'])]:
                cmd=[os.environ['LASER'],'build',path,'--release','--lean',*flags,'--json']
                obj=json.loads(sp.check_output(cmd))
                assert obj['ok'] and obj['verification_mode']=='lean4'
                joined[target]=[obj['lean_approved'],obj['lean_total']-obj['lean_approved']]
            entry.write_text(json.dumps(joined))
        result=probe_shared(dest,name)
        closure={}
        signature(dest/'seams.lsrk',closure)
        return dict(compiler=pin,joined=sources['combined.lsrk'],library=joined,
                    tests=result['tests'],wasm=result['wasm'],approved=result['approved'],
                    residual=result['residual'],modules=closure)

if __name__=='__main__':
    print(json.dumps(check(sys.argv[1]),sort_keys=True))
