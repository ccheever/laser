"""Reproduce the lead build with the generated index confined to scratch."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path
session=Path('..').resolve()
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    root=Path(tmp)/'examples/exact3/session'
    shutil.copytree(session,root,symlinks=True)
    for p in session.parent.iterdir():
        if p!=session:
            (root.parent/p.name).symlink_to(p,target_is_directory=p.is_dir())
    os.environ['TMPDIR']=tmp
    os.environ['PYTHONDONTWRITEBYTECODE']='1'
    subprocess.run([sys.executable,'oracle/index.py',sys.argv[1]],cwd=root,check=True)
