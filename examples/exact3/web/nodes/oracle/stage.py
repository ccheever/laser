"""Stage the complete dependency graph without editing any vendored module."""
import shutil
from pathlib import Path

def stage_modules(work):
    shutil.copy('../types.lsrk',work)
    for f in Path('vendor/base/006').glob('*.lsrk'):
        assert f.read_bytes() == (Path('../../base/snapshot/006')/f.name).read_bytes()
        shutil.copy(f,work)
    for f in Path('vendor/contract').glob('*.lsrk'):
        shutil.copy(f,work)
    shutil.copy('../sanitize/sanitize.lsrk',work)
