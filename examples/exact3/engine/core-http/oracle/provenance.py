"""Name what a mutation sweep ran on (review item 6).

Usage: python3 oracle/provenance.py FILE.lsrk [...] >> oracle/kmutate-provenance.tsv
Run from the crate directory, right after the sweep, with the check
environment loaded. One row per swept file. A recorded sweep counts as
evidence only while every hash in its row still matches.
"""
import hashlib, os, shutil, subprocess, sys
from pathlib import Path


def digest(paths):
    h = hashlib.sha256()
    for p in sorted(paths):
        h.update(str(p).encode() + b'\0' + Path(p).read_bytes() + b'\0')
    return h.hexdigest()


laser = Path(shutil.which(os.environ['LASER'])).resolve()
pin = os.getenv('K_PIN') or os.environ['LASER_PIN']
tests = sorted(Path('oracle').glob('*test*.lsrk')) + [Path('oracle/vectors.txt')]
vendor = sorted(Path('vendor').rglob('*.lsrk'))
others = sorted(p for p in Path('.').glob('*.lsrk'))
script = [Path('oracle/check.py'), Path('oracle/replay.py'), Path('order')]
head = subprocess.run(['git', 'rev-parse', '--short=10', 'HEAD'], text=True, capture_output=True).stdout.strip()
for name in sys.argv[1:]:
    print('\t'.join([
        name, head, pin, digest([laser])[:16],
        digest([name])[:16], digest([p for p in others if p.name != name])[:16],
        digest(tests)[:16], digest(vendor)[:16], digest(script)[:16],
    ]))
