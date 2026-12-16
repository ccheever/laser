"""These are negative language examples. Never include them in the K join."""
import os
import subprocess
from pathlib import Path

for name,reason in [('declarations','unexpected token in K'),('rustc','expected fn or pub fn'),('constant','expected fn or pub fn')]:
    src=Path(os.environ['EA_BUILD'])/(name+'.lsrk')
    src.write_bytes(Path('repro',name+'.invalid').read_bytes())
    run=subprocess.run([os.environ['LASER'],'check',src],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if not run.returncode or reason not in run.stdout:
        raise RuntimeError(run.stdout)
    print(run.stdout.strip())
