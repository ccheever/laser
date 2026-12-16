"""Exercise actual sibling imports before the single-module C ABI build."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

def test(work):
    root = Path(__file__).resolve().parents[1]
    folder = work/'shared'
    folder.mkdir()
    report = dict(sources={}, commands=[])
    for file in sorted((root/'shared').glob('*.lsrk')):
        shutil.copy(file,folder)
        report['sources'][file.name] = hashlib.sha256(file.read_bytes()).hexdigest()

    def run(*cmd):
        report['commands'].append(' '.join(map(str,cmd)).replace(str(root),'$crate').replace(os.environ['LASER'],'$LASER'))
        result = subprocess.run(cmd,cwd=folder,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(result.stdout,flush=True)
        result.check_returncode()
        return result.stdout

    laser=os.environ['LASER']
    total=0
    # The registration graph goes last. publish.py reuses its Wasm
    # binary to check invalid calls against the exact build tested here.
    for path in [*sorted(folder.glob('*_test.lsrk')), folder/'test.lsrk']:
        native=run(laser,'test',path.name)
        a,b=map(int,re.search(r'(\d+)/(\d+) passed',native).groups())
        assert a and a==b
        run(laser,'build',path.name,'--release','--lean','--target=wasm32','-o','tests.wasm')
        wasm=int(run('node',root/'oracle/schedule/wasm.js'))
        assert a==wasm
        if path.name!='test.lsrk':
            run('node',root/'shared'/path.name.replace('_test.lsrk','_edges.js'))
        total+=a
    report.update(native=total, wasm=total, native_arms=3)
    (work/'shared.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    test(Path(sys.argv[1]))
