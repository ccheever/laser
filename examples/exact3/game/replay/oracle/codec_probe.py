"""Exercise public slice preconditions that well-formed K callers cannot violate."""
import os
from pathlib import Path
import shutil


def limits(s, run, cwd=None):
    shutil.copy('oracle/adapter/limits.rs', s/'limits.rs')
    run('rustc', '--edition=2021', '-O', s/'limits.rs', '-L', s, '-lstatic=gr',
        '-o', s/'limits', cwd=cwd)
    run(s/'limits', cwd=cwd)


if __name__ == '__main__':
    # Only used as a second stage in the disposable kmutate copy.
    os.environ['S'] = os.environ['R'] = str(Path.cwd())
    from check import joined, laser, run, s
    src = s/'gr.lsrk'
    src.write_text(joined())
    run(laser, 'build', src, '--lean', '--release', '--emit-abi', s/'abi',
        '--static-lib', s/'libgr.a')
    limits(s, run)
