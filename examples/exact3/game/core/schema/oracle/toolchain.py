"""Use the selected build pair throughout a run, including long Cargo checks."""
from hashlib import sha256
import os
from pathlib import Path
import shutil
import subprocess
import sys


def pin(name, *keys):
    for key in keys:
        if os.environ.get(key):
            return os.environ[key]
    return (Path(os.environ['KPORT']) / name).read_text().strip()


def binaries():
    return {key: sha256(Path(os.environ[key]).read_bytes()).hexdigest()
            for key in ('LASER', 'LASER_LEAN_CHECK')}


def linker(work):
    # Laser requests lld through Clang. Some ld64.lld releases cannot
    # read current SDK stubs. Retry the same link with the SDK's own ld.
    if sys.platform != 'darwin':
        return 'default'
    probe = ['clang', '-fuse-ld=lld', '-x', 'c', '-', '-lm', '-o', work/'link-test']
    def check():
        return subprocess.run(probe, text=True, input='int main(void){return 0;}',
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    result = check()
    if not result.returncode:
        return 'default'
    (work/'link-test.log').write_text(result.stdout)
    ld = subprocess.check_output(['xcrun', '--find', 'ld'], text=True).strip()
    folder = work/'linker'
    folder.mkdir()
    (folder/'ld64.lld').symlink_to(ld)
    os.environ['PATH'] = str(folder) + os.pathsep + os.environ['PATH']
    if shutil.which('ld64.lld') != str(folder/'ld64.lld'):
        raise RuntimeError('SDK linker alias unavailable')
    retry = check()
    if retry.returncode:
        raise RuntimeError(result.stdout + retry.stdout)
    return 'SDK ld after failed lld probe'
