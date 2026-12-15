"""Check the entire base dependency set against the current published snapshot."""
from pathlib import Path

def check():
    root = Path('vendor/base')
    snapshots = [p for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdecimal()]
    latest = max(snapshots, key=lambda p: int(p.name))
    matches = {}
    for path in sorted(root.rglob('*.lsrk')):
        name = path.relative_to(root)
        data = path.read_bytes()
        found = [p.name for p in snapshots if (p/name).is_file() and (p/name).read_bytes() == data]
        current = max(found, default='none')
        print(path, 'matches', current, flush=True)
        if current != latest.name:
            raise ValueError(f'{path} must match snapshot {latest.name}')
        matches[str(name)] = current
    for marker in root.rglob('SNAPSHOT'):
        if marker.read_text().strip() != latest.name:
            raise ValueError(f'{marker} must name {latest.name}')
    return matches
