"""Private build and socket paths, with an exclusive lease on Cargo executables."""
from contextlib import ExitStack
import fcntl
import itertools
import os
from pathlib import Path
import runpy
import secrets
import shutil
import sys
import tempfile


def lease(base, stack):
    for slot in itertools.count():
        path=base if not slot else base/f'launch-slot-{slot}'
        path.mkdir(parents=True,exist_ok=True)
        lock=(path/'.launch.lock').open('a')
        try:
            fcntl.flock(lock,fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            lock.close()
            continue
        stack.enter_context(lock)
        return path


def sockets(base,stack):
    # Darwin sockaddr_un has 104 bytes, including the terminal NUL.
    # Leave space for the private extension containing the PID and nanos.
    lane=os.environ.get('LANE_ROOT')
    parent=Path(lane)/'scratch' if lane else base.parent
    if not lane and len(os.fsencode(parent))>52:
        parent=Path(tempfile.gettempdir())
    for _ in range(100):
        root=parent/secrets.token_hex(2)
        try:
            root.mkdir(mode=0o700)
        except FileExistsError:
            continue
        stack.callback(shutil.rmtree,root)
        return root
    raise RuntimeError('no free session socket directory')


with ExitStack() as stack:
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    base=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    target=lease(base,stack) if mode in ('all','rung2','origin-control') else base
    work=stack.enter_context(tempfile.TemporaryDirectory(prefix='launch-',dir=target))
    temp=sockets(base,stack) if mode in ('all','rung2','origin-control') else work
    os.environ.update(CARGO_TARGET_DIR=str(target),LAUNCH_WORK=work,TMPDIR=str(temp))
    tempfile.tempdir=None
    print('Session launch',mode,Path(work).name,flush=True)
    runpy.run_path('oracle/check.py',run_name='__main__')
