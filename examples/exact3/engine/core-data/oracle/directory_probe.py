"""Exercise the copied directory through the same generated session as the adapter."""
import os, subprocess, tempfile
from pathlib import Path

with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    subprocess.run([os.environ['LASER'],'build','directory.lsrk','--owner','CdDirectory',
                    '--release','--lean','--emit-abi',root/'indexabi','--static-lib',root/'libdirectory.a'],check=True)
    os.environ['CD_DIRECTORY']=str(root/'indexabi/directory.rs')
    subprocess.run(['rustc','--edition=2021','oracle/directory.rs','-L',root,'-lstatic=directory',
                    '-o',root/'directory'],check=True)
    subprocess.run([root/'directory'],check=True)

from limited_directory import limited_directory
limited_directory()
