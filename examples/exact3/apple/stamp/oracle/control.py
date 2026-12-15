"""Reproduce the two library failures with a byte-for-byte reference workspace."""
import fcntl
import os
from pathlib import Path
import shutil
import subprocess

from integration import env,work

names = [
    'build::canvas::tests::canvas_archives_use_the_snapshot_with_a_workspace_wrapper_configured',
    'ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result',
]
with (work/'integration.lock').open('a') as lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    dest=work/'overlay'
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(Path(os.environ['RUST_TREE']).resolve(),dest,symlinks=True,
                    ignore=shutil.ignore_patterns('.git','target'))
    subprocess.run(['git','init','-q'],cwd=dest,check=True)
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','--','--exact',*names]
    raise SystemExit(subprocess.run(cmd,cwd=dest,env=env).returncode)
