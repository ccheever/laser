"""Reuse the engine worker's own overlay without altering its adapter."""
import os,runpy,shutil
from pathlib import Path
module=Path('vendor/engine/worker')
worker=runpy.run_path(str(module/'oracle/adapter/install.py'))

def restore(tree,rust):
    worker['restore'](tree,rust)

def install(tree,work,rust):
    # Both adapters reference the same generated object. Each native
    # archive is looked up under its crate's original link name.
    from adapter.trace import trace
    shutil.copyfile(trace(work/'abi/android_session.rs',work),work/'abi/worker.rs')
    shutil.copyfile(work/'libandroid_session.a',work/'libworker.a')
    os.environ['EW_LIB']=str(work)
    cwd=Path.cwd()
    try:
        os.chdir(module)
        worker['install'](tree,work,rust)
    finally:
        os.chdir(cwd)
