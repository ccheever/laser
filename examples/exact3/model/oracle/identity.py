"""Authenticate the pinned inputs, including an exported tree without .git."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil

def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

reference=json.loads(Path('oracle/reference.json').read_text())
tree=Path(os.environ['RUST_TREE'])
for name,sha in reference['files'].items():
    if digest(tree/name)!=sha:
        raise SystemExit('Rust reference changed: '+name)
pin_file=os.environ.get('MODEL_PIN_FILE')
if not pin_file and os.environ.get('KPORT'):
    pin_file=Path(os.environ['KPORT'])/'compiler-pin'
pin=Path(pin_file or 'oracle/compiler-pin').read_text().strip()
if not re.fullmatch('[0-9a-f]{40}',pin):
    raise SystemExit('Invalid compiler pin')
print(json.dumps({
    'rust_pin':reference['pin'],
    'rust_files_checked':len(reference['files']),
    'reference_manifest_sha256':digest('oracle/reference.json'),
    'compiler_pin':pin,
    'compiler_pin_source':'external file' if pin_file else 'checked-in pin',
    'compiler_sha256':digest(shutil.which(os.environ['LASER'])),
    'lean_checker_sha256':digest(shutil.which(os.environ['LASER_LEAN_CHECK'])),
},sort_keys=True))
