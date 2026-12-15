"""Capture actual build provenance before running the oracle."""
import json
import os
from pathlib import Path
import shutil
import subprocess

def command(*args, cwd=None):
    return subprocess.check_output(args,cwd=cwd,text=True).strip()

def head(tree):
    return command('git','rev-parse','--verify','HEAD',cwd=tree)

rust=Path(os.environ['RUST_TREE'])
binary=Path(shutil.which(os.environ['LASER'])).resolve()
compiler=Path(os.environ.get('LASER_SOURCE',binary.parent))
version=command('rustc','--version',cwd=rust)
assert command('rustc','--version')==version, 'rustc differs between oracle and adapter'
pin=os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or head(compiler)
versions=dict(rustc=version,compiler=pin,
              rust=head(rust) if (rust/'.git').exists() else os.environ.get('EXACT3_PIN','unversioned tree'))
print(versions)
(Path(os.environ['EA_BUILD'])/'versions.json').write_text(json.dumps(versions))
