"""Report the actual executables and keep all new results out of the checkout."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess


def pins(rust, laser):
    version = subprocess.check_output([laser, '--version'], text=True).strip()
    commit = re.search(r'\bgit=([a-f0-9]{40})\b', version)[1]
    for var in ('K_PIN', 'LASER_PIN', 'LASER_COMMIT'):
        if os.environ.get(var) and os.environ[var] != commit:
            raise RuntimeError(f'{var} disagrees with {version}')
    path = shutil.which(laser)
    result = dict(compiler=commit, laser_version=version, host=platform.platform(),
                  compiler_sha256=hashlib.sha256(Path(path).read_bytes()).hexdigest())
    if rust is None:
        return result
    rustc = subprocess.check_output(['rustc', '--version'], cwd=rust, text=True).strip()
    if rustc.split()[1] != '1.100.1':
        raise RuntimeError(rustc)
    exact = os.environ.get('EXACT3_PIN')
    if (rust/'.git').exists() or not exact:
        actual = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=rust, text=True).strip()
        if exact and actual != exact:
            raise RuntimeError('EXACT3_PIN disagrees with RUST_TREE')
        exact = actual
    assert re.fullmatch('[0-9a-f]{40}', exact)
    return dict(result, exact3=exact, rustc=rustc)


def save(name, result):
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'session_cases'
    target.mkdir(parents=True, exist_ok=True)
    data = json.dumps(result, indent=2) + '\n'
    (target/name).write_text(data)
    print('Wrote', target/name, flush=True)
    # The parent removes the evidence in its disposable replica before launch.
    # Never replace a checked-in file, even if invoked from a Git archive.
    if name == 'evidence.json' and not Path(name).exists():
        with Path(name).open('x') as out:
            out.write(data)
