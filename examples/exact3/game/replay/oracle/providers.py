"""Check the actual files used in the join against this checkout."""
from pathlib import Path


def verify():
    snapshots = sorted(p for p in Path('../../base/snapshot').iterdir() if p.name.isdecimal() and p.is_dir())
    latest = snapshots[-1]
    files = set(Path('vendor').rglob('*.lsrk'))
    assert files == {Path(f) for f in Path('modules').read_text().split() if f.startswith('vendor/')}
    versions = {}
    for f in sorted(files):
        if f.parts[1] == 'base':
            matches = [p.name for p in snapshots if (p/f.name).is_file() and (p/f.name).read_bytes()==f.read_bytes()]
            print(f, 'matches base snapshots', ', '.join(matches) or 'none', flush=True)
            if latest.name not in matches or f.parent.name != latest.name:
                raise ValueError(f'{f} must match base snapshot {latest.name}')
            versions[str(f)] = matches
        else:
            src = Path('..') / f.relative_to('vendor')
            if src.read_bytes() != f.read_bytes():
                raise ValueError(f'{f} differs from {src}')
            versions[str(f)] = str(src)
    print('providers verified', len(versions), flush=True)
    return versions
