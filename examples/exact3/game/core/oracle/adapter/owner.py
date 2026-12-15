"""Build the persistent page owner using the exact shared Entity layout."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
from imports import provider


def build(out):
    directory = out/'break-owner'
    binding = directory/'abi/break_owner.rs'
    source = here.parents[1]/'world/break_owner.lsrk'
    if directory.exists():
        assert binding.is_file() and (out/'libbreaks.a').stat().st_size
        assert (directory/'break_owner.lsrk').read_bytes() == source.read_bytes()
        assert (directory/'fields.lsrk').read_text() == provider(['GcEntity'])
        return binding
    directory.mkdir()
    (directory/'fields.lsrk').write_text(provider(['GcEntity']))
    shutil.copy(source, directory)
    subprocess.run([os.environ['LASER'], 'build', 'break_owner.lsrk',
                    '--owner', 'GcBreakPage', '--release', '--lean',
                    '--emit-abi', 'abi', '--static-lib', out/'libbreaks.a'],
                   cwd=directory, check=True)
    return binding


if __name__ == '__main__':
    build(Path(sys.argv[1]).resolve())
