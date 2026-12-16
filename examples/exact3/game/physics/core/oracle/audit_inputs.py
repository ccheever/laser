"""Bind a per-module trial to its compiler, code, scripts, vectors and vendors."""
from functools import lru_cache
from hashlib import sha256
from pathlib import Path
import json,os
from mutant import program,policies

def digest(parts):
    return sha256(json.dumps(parts,sort_keys=True,separators=(',',':')).encode()).hexdigest()

def files(paths):
    return digest({str(p):sha256(Path(p).read_bytes()).hexdigest() for p in paths})

@lru_cache(None)
def common():
    vendor=files(p for p in Path('vendor').rglob('*') if p.is_file())
    scripts=files(['modules','oracle/mutant.py','oracle/join.py','oracle/audit_inputs.py','oracle/audit.py'])
    return dict(vendor=vendor,scripts=scripts)

def inputs(file):
    # Hash each pruned program including the shared K bodies and actual selected
    # test functions and vector rows. Do not invalidate unrelated vector groups.
    return dict(**common(),laser=os.getenv('K_PIN') or os.environ['LASER_PIN'],
                implementation=files([file]),
                trials=[sha256(program(file,tie).encode()).hexdigest() for tie in policies(file)])

def fingerprint(file):
    return digest(inputs(file))
