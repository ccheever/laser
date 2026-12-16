"""Verify the latest published base. Crate-only exports carry the same hashes."""
from pathlib import Path
from hashlib import sha256
import os

published = Path(os.environ.get('EXACT3_BASE_SNAPSHOTS', '../../base/snapshot'))
locked = {Path(p): h for h, p in (line.split() for line in Path('oracle/base.sha256').read_text().splitlines())}
files = set(Path('vendor/base').rglob('*.lsrk'))
if not files or files != set(locked):
    raise SystemExit('Unexpected base file inventory')
snapshots = sorted(p for p in published.glob('[0-9][0-9][0-9]') if p.is_dir())
for path in sorted(files):
    data = path.read_bytes()
    version = path.parent.name
    if snapshots:
        matches = [p for p in snapshots if (p/path.name).is_file() and (p/path.name).read_bytes() == data]
        if not matches or matches[-1] != snapshots[-1]:
            raise SystemExit(f'{path} differs from latest base {snapshots[-1]}')
        version = matches[-1].name
    if sha256(data).hexdigest() != locked[path]:
        raise SystemExit(f'{path} differs from published SHA-256')
    print(f'{path.name} matches base snapshot {version}', 'byte for byte' if snapshots else 'by SHA-256')
