"""Identify tools actually used even when the client checkout is a tarball."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess


def revision(path, fallback):
    run = subprocess.run(['git', '-C', str(path), 'rev-parse', '--verify', 'HEAD'],
                         text=True, capture_output=True)
    if run.returncode == 0:
        return run.stdout.strip()
    pin = os.environ.get(fallback)
    if not pin:
        raise SystemExit(f'No checkout at {path}. Set {fallback} for a standalone distribution.')
    return pin


binary = Path(shutil.which(os.environ['LASER'])).resolve()
info = dict(laser=os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or revision(binary.parent, 'K_PIN'),
            laser_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
            exact3=os.environ.get('EXACT3_PIN') or revision(Path(os.environ['RUST_TREE']), 'EXACT3_PIN'))
(Path(os.environ['S'])/'revisions.json').write_text(json.dumps(info))
