"""Run from the style root, writing results only in storage and scratch."""
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path

here = Path('storage')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c


def start():
    c.work.mkdir(exist_ok=True, parents=True)
    pin = os.environ['K_PIN']
    c.report['compiler_pin'] = c.run('git', 'rev-parse', '--verify', pin+'^{commit}').strip()
    c.report['rustc'] = c.run('rustc', '--version').strip()
    assert c.report['rustc'].split()[1] == os.environ['RUSTUP_TOOLCHAIN']
    assert c.report['rust_pin']
    c.report['compiler_sha256'] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()


