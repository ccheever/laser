"""Only accept verbatim copies of the current published base snapshot."""
import os
from pathlib import Path


def verify():
    root = Path('vendor/base')
    latest = max(p for p in Path(os.getenv('CE_BASE_SNAPSHOTS','../../../base/snapshot')).iterdir() if p.name.isdigit())
    files = {}
    for path in sorted(root.rglob('*')):
        if not path.is_file():
            continue
        sub = path.relative_to(root)
        if sub.parts[0].isdigit():
            sub = Path(*sub.parts[1:])
        if path.read_bytes() != (latest / sub).read_bytes():
            raise ValueError(f'{path} differs from base snapshot {latest.name}')
        files[str(path)] = latest.name
        print(path, 'matches base snapshot', latest.name, flush=True)
    if not files:
        raise ValueError('empty base snapshot')
    return files
