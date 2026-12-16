"""Recheck the exact upstream modules used in group handoffs."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
from test_report import OPTIONS, validate

root=Path(__file__).resolve().parents[1]
src=root/'shared/vendor'
out=root/'shared/providers.json'

def inventory():
    snapshot=json.loads((src/'sources.json').read_text())
    hashes={str(p.relative_to(src)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in src.rglob('*') if p.is_file() and p.name!='sources.json'}
    assert hashes==snapshot['sha256']
    return hashlib.sha256((src/'sources.json').read_bytes()).hexdigest()

def gpu_tests(folder):
    # Use the provider's own entry point, including its wrappers
    # for command methods without a direct test call.
    consumer=runpy.run_path(str(folder/'check.py'))['consumer']
    (folder/'gpu_test.lsrk').write_text(consumer())

def check(work):
    result=dict(snapshot=inventory(),compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],tests={})
    dest=work/'foreign'
    shutil.copytree(src,dest)
    gpu_tests(dest/'gpu/device/shared')
    laser=os.environ['LASER']
    for path in sorted(dest.rglob('*_test.lsrk')):
        folder=path.parent
        name=path.name
        def run(*cmd):
            p=subprocess.run(cmd,cwd=folder,text=True,stdout=subprocess.PIPE)
            if p.returncode:
                print(p.stdout[-1500:],flush=True)
                p.check_returncode()
            return p.stdout
        n=validate(run(laser,'test',name,*OPTIONS),name)
        log=run(laser,'build',name,'--release','--lean','--target=wasm32','-o','tests.wasm')
        wasm=int(run('node',root/'shared/foreign.js'))
        assert wasm==n
        m=re.search(r'LEAN (\d+)/(\d+)',log)
        assert m,log
        result['tests'][str(path.relative_to(dest))]=dict(native=n,wasm=wasm,arms=3,
            wasm_approved=int(m[1]),wasm_total=int(m[2]))
    assert len(result['tests'])==8
    data=json.dumps(result,indent=2)+'\n'
    (work/'providers.json').write_text(data)
    if '--record' in sys.argv:
        out.write_text(data)
    else:
        assert result==json.loads(out.read_text())
    print('Provider tests per target',sum(row['wasm'] for row in result['tests'].values()))

if __name__=='__main__':
    check(Path(sys.argv[1]).resolve())
