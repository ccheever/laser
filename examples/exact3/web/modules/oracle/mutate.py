"""Build and run the unchanged replay suite in each kmutate working copy."""
import os
from pathlib import Path as P
import shutil, subprocess, sys, tempfile

def trial():
    from stage import stage
    from check import replay
    from vectors import replay as cases
    group=P(os.environ["MODULES_ROOT"])
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
        d=P(temp)
        for p in P('vendor/base').glob('*/*.lsrk'): shutil.copy(p,d)
        shutil.copy(group.parent/'types.lsrk',d)
        tests='\n'.join([*replay(),*cases(),P('oracle/private.lsrk').read_text()])
        code=stage(d,group)+'\n'+tests
        src=d/'replay.lsrk'
        src.write_text(code)
        wasm=d/'replay.wasm'
        # The dev profile keeps every run-time check and halves the build time of a trial.
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--dev','--target=wasm32','-o',wasm],check=True)
        subprocess.run(['node','oracle/wasm.mjs',wasm,str(tests.count('pub fn test_'))],check=True,timeout=15)

if __name__=='__main__':
    assert '--trial' in sys.argv, 'use oracle/sweep.py for sweeps'
    trial()
