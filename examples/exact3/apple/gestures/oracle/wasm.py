from test import test
from pathlib import Path
import os,sys,subprocess
def run():
    d=Path(os.environ.get('GESTURE_OUT',os.environ['TMPDIR']))
    src=test(d/'traces.lsrk')
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',d/'replay.wasm','--json'],check=True,stdout=(d/'wasm-build.json').open("w"))
    subprocess.run(['node','oracle/wasm.mjs',d/'replay.wasm'],check=True)
if __name__=='__main__': run()
