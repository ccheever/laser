"""Verify shared files against the published release or its standalone digest list."""
import hashlib
import json
from pathlib import Path

def check():
    manifest=json.loads(Path('oracle/base.json').read_text())
    base=Path('vendor/base')
    files={str(f.relative_to(base)):f for f in base.rglob('*.lsrk')}
    assert set(files)==set(manifest['sha256'])
    snapshots=Path('../base/snapshot')
    pin=manifest['snapshot']
    if snapshots.is_dir():
        latest=max(p.name for p in snapshots.iterdir() if p.is_dir() and p.name.isdecimal())
        pin=latest
        manifest['snapshot']=pin
    for name,path in sorted(files.items()):
        content=path.read_bytes()
        if snapshots.is_dir():
            assert content==(snapshots/pin/name).read_bytes(),path
        assert hashlib.sha256(content).hexdigest()==manifest['sha256'][name],path
        print('base',name,'snapshot',pin,flush=True)
    return manifest
