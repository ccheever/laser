"""Enforce the newest published snapshot on every entry to the harness."""
import os
from pathlib import Path

def snapshots():
    root=Path(os.environ.get('BASE_SNAPSHOTS','../../base/snapshot'))
    versions=sorted(p for p in root.iterdir() if p.is_dir() and p.name.isdigit())
    assert versions,'no published snapshots'
    files=sorted(Path('vendor/base').rglob('*.lsrk'))
    assert files
    result={}
    for path in files:
        name=path.relative_to('vendor/base')
        # A later snapshot can publish identical bytes under a new name.
        assert len(name.parts)>1 and name.parts[0].isdigit(),path
        rel=Path(*name.parts[1:])
        matches=[v.name for v in versions if (v/rel).is_file() and (v/rel).read_bytes()==path.read_bytes()]
        print(path,'matches',','.join(matches) or 'none',flush=True)
        assert versions[-1].name in matches,('edited or stale base',path)
        result[str(path)]=matches
    return result
