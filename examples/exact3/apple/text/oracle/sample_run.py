"""Executed in kmutate's disposable copy with a single K file changed."""
from pathlib import Path
import os, subprocess, sys
path=Path('sample.lsrk')
path.write_text(Path('before.inc').read_text()+Path(sys.argv[1]+'.lsrk').read_text()+Path('after.inc').read_text())
laser=os.environ['LASER']
if 'fast' in sys.argv:
    subprocess.run([laser,'build',path,'--target=wasm32','--release','--lean','-o','sample.wasm'],check=True)
    # A guard mutation can make a rollback pop an empty arena forever.
    # Time only the short replay, never the compiler.
    subprocess.run(['node','wasm.js','sample.wasm'],check=True,timeout=30)
else:
    subprocess.run([laser,'test',path,'--native-timeout-ms','3600000','--json'],check=True)
