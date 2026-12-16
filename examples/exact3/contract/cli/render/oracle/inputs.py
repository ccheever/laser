"""Validate the shared vendor tree and constrain the lead's scratch cache to exact matches."""
import hashlib
import json
import os
from pathlib import Path

cli = Path(__file__).resolve().parents[2]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'contract-check'


def digest(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True).encode()).hexdigest()


def snapshot():
    root = cli/'../../base/snapshot'
    newest = max((d for d in root.iterdir() if d.name.isdigit()),key=lambda d:int(d.name))
    vendor = cli/'vendor/base'
    files = {}
    for path in sorted(vendor.rglob('*.lsrk')):
        name = path.relative_to(vendor).as_posix()
        data = path.read_bytes()
        if not (newest/name).is_file() or (newest/name).read_bytes()!=data:
            raise RuntimeError(f'vendor/base/{name} differs from snapshot {newest.name}')
        files[name] = hashlib.sha256(data).hexdigest()
    assert files and {'fields.lsrk','number.lsrk','text.lsrk'} <= files.keys()
    return dict(snapshot=newest.name,files=len(files),sha256=digest(files))
