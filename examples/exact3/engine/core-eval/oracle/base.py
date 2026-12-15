"""Compare each vendored file to the published snapshot, including the license."""
from pathlib import Path
import hashlib
import json

vendor = Path('vendor/base')
snapshot = (vendor / 'SNAPSHOT').read_text().strip()
published = Path('../../base/snapshot')
hashes = json.loads(Path('oracle/base.json').read_text())
paths = sorted(p.relative_to(vendor) for p in vendor.rglob('*') if p.is_file() and p.name!='SNAPSHOT')
assert [str(p) for p in paths] == sorted(hashes['files'])
assert snapshot == hashes['snapshot']
if published.is_dir():
    latest = max(p.name for p in published.iterdir() if p.is_dir() and p.name.isdigit())
    assert snapshot == latest, (snapshot, latest)
for path in paths:
    data = (vendor / path).read_bytes()
    if published.is_dir():
        assert data == (published / snapshot / path).read_bytes(), path
    # Also works with only this crate extracted from the repository.
    assert hashlib.sha256(data).hexdigest() == hashes['files'][str(path)], path
    print('base snapshot', snapshot, path)
