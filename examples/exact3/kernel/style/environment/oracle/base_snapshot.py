"""Resolve the newest base by content, even if its label changed."""
import hashlib
import json
from pathlib import Path


def validate():
    snapshots=Path('vendor/base/snapshot')
    upstream=Path('../../base/snapshot')
    digests=json.loads(Path('oracle/base.json').read_text())
    roots=[p for p in snapshots.iterdir() if p.is_dir()]
    assert len(roots)==1,roots
    shipped=roots[0]
    newest=max((p for p in upstream.iterdir() if p.name.isdigit()),key=lambda p:int(p.name)) if upstream.is_dir() else None
    files=sorted(p for p in snapshots.parent.rglob('*') if p.is_file())
    assert files and {str(p.relative_to(shipped)) for p in files}==digests.keys()
    for path in files:
        rel=str(path.relative_to(shipped))
        data=path.read_bytes()
        assert hashlib.sha256(data).hexdigest()==digests[rel],path
        if newest:
            assert data==(newest/rel).read_bytes(),f'refresh {path} from {newest}'
            print(path,'equals base',newest.name,flush=True)
        else:
            print(path,'matches pinned digest',shipped.name,flush=True)
    return dict(snapshot=(newest or shipped).name,vendored=shipped.name,files=digests)
