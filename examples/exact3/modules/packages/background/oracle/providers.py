"""Use the published snapshots in a checkout, or their hashes in a detached crate."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def verify_base():
    root = Path('vendor/base')
    pin = json.loads(Path('oracle/base.json').read_text())
    base = Path(os.environ.get('EXACT3_K_BASE', '../../../base'))
    if base.is_dir() or 'EXACT3_K_BASE' in os.environ:
        subprocess.run([sys.executable, '-B', base/'refresh.py', root], check=True)
        latest = max(p.name for p in (base/'snapshot').glob('[0-9][0-9][0-9]'))
        # Snapshot numbers advance even when these four files do not.
        pin['snapshot'] = latest
        for name in pin['sha256']:
            current = (base/'snapshot'/latest/name).read_bytes()
            if current != (root/name).read_bytes():
                sys.exit(f"{root/name} differs from base snapshot {latest}")
            pin['sha256'][name] = hashlib.sha256(current).hexdigest()
    # A crate-only archive has no siblings. Keep the same byte check there.
    actual = {}
    for path in sorted(root.rglob('*.lsrk')):
        name = path.relative_to(root).as_posix()
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if path.is_symlink() or pin['sha256'].get(name) != digest:
            sys.exit(f"{path} differs from base snapshot {pin['snapshot']}")
        actual[name] = digest
        print(f"{path} matches snapshot {pin['snapshot']}", flush=True)
    if not actual or actual != pin['sha256']:
        sys.exit("Incomplete vendor/base snapshot")
    return pin
