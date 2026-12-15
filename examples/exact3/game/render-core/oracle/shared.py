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
    native=run(laser,'test','test.lsrk')
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',native).groups())
    assert a and a==b
    run(laser,'build','test.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    wasm=int(run('node',root/'oracle/schedule/wasm.js'))
    assert a==wasm
    report.update(native=a, wasm=wasm, native_arms=3)
    (work/'shared.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    test(Path(sys.argv[1]))
