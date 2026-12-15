"""Rebuild the joined K archive in the copy and compare the committed trace."""
import os
from pathlib import Path
import subprocess
import tempfile
from join import source

with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)
    src=path/'webmotion.lsrk'
    src.write_text(source())
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean','--emit-abi',path,
                    '--static-lib',path/'libwm.a'],check=True)
    subprocess.run(['rustc','--edition=2021','oracle/compare.rs','-L',path,'-lstatic=wm',
                    '-o',path/'compare'],check=True,env=dict(os.environ,BINDINGS=str(path/'webmotion.rs')))
    subprocess.run([path/'compare','oracle/trace.txt'],check=True,timeout=30)
