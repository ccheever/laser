"""A single module and its fixed boundary tests. No Rust build in this path."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

def inputs(name):
    pending = [Path(name+'.lsrk')]
    seen = []
    while pending:
        file = pending.pop()
        if file in seen:
            continue
        seen.append(file)
        pending.extend(Path(p) for p in re.findall('^from "([^"]+)" import ',file.read_text(),re.M))
    return list(reversed(seen))+[Path('oracle/cases')/(name+'.lsrk')]

def exercise(name, mode):
    code = '\n'.join(p.read_text() for p in inputs(name))
    code = re.sub('^from .*','',code,flags=re.M)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        path = Path(tmp)
        (path/'tests.lsrk').write_text(code)
        def run(*args):
            return subprocess.check_output(args,cwd=tmp,text=True)
        if mode=='fast':
            run(os.environ['LASER'],'build','tests.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm')
            return int(run('node',Path('oracle/run-wasm.js').resolve()))
        return run(os.environ['LASER'],'test','tests.lsrk','--json','--native-timeout-ms','3600000')

if __name__=='__main__':
    print(exercise(*sys.argv[1:]))
