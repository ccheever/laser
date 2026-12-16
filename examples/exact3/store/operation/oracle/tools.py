"""Snapshot the selected binaries before the build and verify them at publication."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess


def identity():
    laser = subprocess.check_output([os.environ['LASER'], '--version'], text=True).strip()
    pin = re.search(r'\bgit=([0-9a-f]{40})\b', laser)[1]
    source = re.search(r'\bsource=([0-9a-f]{64})\b', laser)[1]
    rustc = subprocess.check_output(['rustup', 'which', 'rustc'], cwd=os.environ['R'], text=True).strip()
    version = subprocess.check_output([rustc, '--version'], text=True).strip()
    return {
        'compiler_pin': pin,
        'compiler_source_sha256': source,
        'laser_sha256': hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
        'lean_checker_sha256': hashlib.sha256(Path(os.environ['LASER_LEAN_CHECK']).read_bytes()).hexdigest(),
        'rustc': version,
    }


if __name__ == '__main__':
    print(json.dumps(identity()))
