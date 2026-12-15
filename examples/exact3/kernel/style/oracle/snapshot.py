"""Verify the published base bytes, including in a standalone crate copy."""
from pathlib import Path
import json, hashlib

def validate():
    shipped = Path("vendor/base/snapshot")
    upstream = Path("../../base/snapshot")
    release = "006"
    if upstream.is_dir():
        assert max(p.name for p in upstream.iterdir() if p.is_dir() and p.name.isdigit()) == release, "refresh base"
    digests = json.loads(Path("oracle/base.json").read_text())
    files = sorted(p for p in shipped.parent.rglob("*") if p.is_file())
    assert files and {str(p.relative_to(shipped/release)) for p in files} == digests.keys()
    for path in files:
        rel = str(path.relative_to(shipped/release))
        data = path.read_bytes()
        assert hashlib.sha256(data).hexdigest() == digests[rel], path
        if upstream.is_dir():
            assert data == (upstream/release/rel).read_bytes(), path
        print(path, "equals base", release, flush=True)
    return dict(snapshot=release, files=digests)
