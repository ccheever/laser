"""Snapshot the selected binaries before the build and verify them at publication."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess


def identity():
    pin = os.environ.get('LASER_PIN') or os.environ['K_PIN']
    assert re.fullmatch('[0-9a-f]{40}', pin)
    assert os.environ.get('K_PIN', pin) == pin, 'inconsistent K compiler pins'
    if 'KPORT' in os.environ:
        deployed = Path(os.environ['KPORT'])/'compiler-pin'
        if deployed.is_file():
            assert deployed.read_text().strip() == pin, 'refresh the stale compiler environment'
    rustc = subprocess.check_output(['rustup', 'which', 'rustc'], cwd=os.environ['R'], text=True).strip()
    version = subprocess.check_output([rustc, '--version'], text=True).strip()
    return {
        'compiler_pin': pin,
        'laser_sha256': hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
        'lean_checker_sha256': hashlib.sha256(Path(os.environ['LASER_LEAN_CHECK']).read_bytes()).hexdigest(),
        'rustc': version,
    }


if __name__ == '__main__':
    print(json.dumps(identity()))
