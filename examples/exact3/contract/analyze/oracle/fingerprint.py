"""Name a mutation build by its inputs. No pass/fail results are cached."""
import hashlib
import os
from pathlib import Path
from private import private


def fingerprint(source):
    digest = hashlib.sha256()
    def add(name, data):
        digest.update(name.encode()+b'\0'+hashlib.sha256(data).digest())
    add('compiler', os.environ['K_PIN'].encode())
    add('joined', source.encode())
    add('private', private().encode())
    for path in sorted(Path('vendor').rglob('*')):
        if path.is_file():
            add(str(path), path.read_bytes())
    for name in ('vectors', 'bounds.js', 'wasm.js', 'replay.py', 'fingerprint.py'):
        add(name, Path('oracle', name).read_bytes())
    return digest.hexdigest()
