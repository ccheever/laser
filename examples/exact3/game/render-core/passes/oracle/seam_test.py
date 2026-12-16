"""Test each new consumer with the exact same provider visibility as the join."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile
import link
import join

def files(name):
    return link.imports([Path(name+'.lsrk').resolve()])+[Path('oracle/cases')/(name+'.lsrk')]

def test(name,mode):
    body='\n'.join(join.linked_source(p) for p in files(name))
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        (Path(tmp)/'tests.lsrk').write_text(re.sub('^from .*','',body,flags=re.M))
        def run(*args): return subprocess.check_output(args,cwd=tmp,text=True)
        if mode=='fast':
            run(os.environ['LASER'],'build','tests.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm')
            return int(run('node',Path('oracle/run-wasm.js').resolve()))
        return run(os.environ['LASER'],'test','tests.lsrk','--json','--native-timeout-ms','3600000')

if __name__=='__main__': print(test(*sys.argv[1:]))
