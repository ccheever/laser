"""Refuse hand-selected faults in the smallest relevant Wasm replay."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys
from mutations import edits
from sweep import affected, functions

here=Path(__file__).resolve().parent

def inputs(work,compiler):
    digest=hashlib.sha256(compiler.encode())
    for path in [work/'tests.lsrk',Path(__file__),here/'sweep.py',here/'mutations.py',here/'wasm.js']:
        digest.update(path.read_bytes())
    return digest.hexdigest()

def validate(work,compiler):
    report=json.loads((here/'seed-results.json').read_text())
    assert report['inputs']==inputs(work,compiler),'stale seeds, run ./check.sh seeds'
    assert list(report['refused'])==[key for key,_,_ in edits]
    return report['inputs']

def execute(work,compiler):
    text=(work/'tests.lsrk').read_text()
    prod=(work/'storage.lsrk').read_text()
    parts=functions(prod)
    results={}
    controls=set()
    def replay(source,name):
        (work/'fault.lsrk').write_text(source)
        with (work/(name+'.build')).open('w') as log:
            subprocess.run([os.environ['LASER'],'build','fault.lsrk','--release','--lean',
                            '--target=wasm32','-o','tests.wasm'],cwd=work,check=True,stdout=log,stderr=subprocess.STDOUT)
        p=subprocess.run(['node',here/'wasm.js','subset'],cwd=work,
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(name+'.log')).write_text(p.stdout)
        return p
    for label,before,after in edits:
        assert prod.count(before)==1,label
        fn,=[k for k,v in parts.items() if before in v]
        suite=affected(text,[fn])
        digest=hashlib.sha256(suite.encode()).digest()
        if digest not in controls:
            control=replay(suite,'control-'+label)
            assert not control.returncode,control.stdout
            controls.add(digest)
        p=replay(suite.replace(before,after,1),label)
        case=re.search(r'(laser_test_rc_\w+) failed with status',p.stdout)
        if p.returncode and case:
            results[label]=case[1]
        elif p.returncode and 'last directory cannot reuse chunk zero' in p.stdout:
            results[label]='last directory'
        else:
            print('Unexpected result',label,p.stdout[-450:],flush=True)
        if len(results)%20==0: print('Refused',len(results),flush=True)
    assert len(results)==len(edits),len(results)
    report=dict(inputs=inputs(work,compiler),controls=len(controls),refused=results)
    (here/'seed-results.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    execute(Path(sys.argv[1]),os.environ['STORAGE_PIN'])
