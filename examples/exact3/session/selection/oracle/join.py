"""Run the lead build on a private copy. Write no root indexes in the checkout."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path

# Optional diagnostic only. Feed missing groups' published tests to the
# stock suite runner without editing any other group's files or tests.
local="""
import os, runpy, sys
from pathlib import Path
sys.path.insert(0, 'oracle')
import suite, index
original=suite.cases
def dispatch(name):
    if name not in ('selection','transport'):
        return original(name)
    cwd=Path.cwd()
    try:
        os.chdir(name)
        return runpy.run_path('oracle/render.py')['replay']()
    finally:
        os.chdir(cwd)
suite.cases=dispatch
assert index.check(index.plan(),'k-only',None)
"""

session=Path('..').resolve()
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    root=Path(tmp)/'examples/exact3/session'
    shutil.copytree(session,root,symlinks=True)
    for p in session.parent.iterdir():
        if p!=session:
            (root.parent/p.name).symlink_to(p,target_is_directory=p.is_dir())
    os.environ['TMPDIR']=tmp
    os.environ['PYTHONDONTWRITEBYTECODE']='1'
    args=['-c',local] if sys.argv[1]=='registered' else ['oracle/index.py',sys.argv[1]]
    subprocess.run([sys.executable,*args],cwd=root,check=True)
