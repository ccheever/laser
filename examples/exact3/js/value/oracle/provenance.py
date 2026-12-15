"""Bind results to the selected compiler executable and the invoked Rust toolchain."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

out = Path(os.environ['JV_OUT'])
laser = Path(shutil.which(os.environ['LASER'])).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()

def command(*args):
    return subprocess.check_output(args, text=True).strip()

def commit(path, supplied, file):
    # A distributed compiler or exported source may have no git history.
    value = os.environ.get(supplied)
    if not value and supplied == 'COMPILER_PIN':
        value = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
    if not value and os.environ.get('KPORT'):
        pin = Path(os.environ['KPORT']) / file
        if pin.is_file():
            value = pin.read_text().strip()
    if not value:
        value = command('git', '-C', path, 'rev-parse', 'HEAD')
    if not re.fullmatch('[0-9a-f]{40}', value):
        raise ValueError(f'provide {supplied} for a source archive')
    return value

info = {
    'compiler_pin': commit(laser.parent, 'COMPILER_PIN', 'compiler-pin'),
    'compiler_sha256': hashlib.sha256(laser.read_bytes()).hexdigest(),
    'rustc': command('rustc', '--version'),
    'exact3_pin': commit(rust, 'EXACT3_PIN', 'exact3-pin'),
}
stamp = out/'provenance.json'
if sys.argv[1] == 'start':
    stamp.write_text(json.dumps(info, indent=2)+'\n')
    print(info, flush=True)
elif json.loads(stamp.read_text()) != info:
    sys.exit('Compiler, toolchain or reference changed during check')
