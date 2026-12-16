"""Compare each vendored base file, including the license, with the published snapshots.

R13: a file must equal some published snapshot byte for byte; an edited copy
is a private fork and fails. Each line names the snapshots the file equals
and the newest published one, so a later snapshot does not fail a copy that
is still current in content. The committed hashes keep the comparison
possible when only this crate is extracted from the repository.
"""
from pathlib import Path
import hashlib
import json

vendor = Path('vendor/base')
label = (vendor / 'SNAPSHOT').read_text().strip()
published = Path('../../base/snapshot')
hashes = json.loads(Path('oracle/base.json').read_text())
paths = sorted(p.relative_to(vendor) for p in vendor.rglob('*') if p.is_file() and p.name != 'SNAPSHOT')
assert [str(p) for p in paths] == sorted(hashes['files'])
assert label == hashes['snapshot']
snapshots = sorted(p.name for p in published.iterdir() if p.is_dir() and p.name.isdigit()) if published.is_dir() else []
newest = snapshots[-1] if snapshots else None
stale = []
for path in paths:
    data = (vendor / path).read_bytes()
    assert hashlib.sha256(data).hexdigest() == hashes['files'][str(path)], path
    if not snapshots:
        print('base hash', label, path)
        continue
    equal = [s for s in snapshots if (published / s / path).is_file() and (published / s / path).read_bytes() == data]
    assert equal, f'{path} equals no published snapshot: a private fork'
    assert label in equal, (path, label, equal)
    if newest not in equal:
        stale.append(str(path))
    print('base', path, 'equals', ' '.join(equal), 'newest', newest)
if snapshots:
    print('base vendored', label, 'newest', newest, 'stale', len(stale), *stale)
