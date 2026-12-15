"""Require published, unedited inputs before building either library."""
from pathlib import Path

def verify_vendor():
    root = next(p for p in Path.cwd().parents if p.name == 'exact3')
    snapshots = sorted(p for p in (root/'base/snapshot').iterdir() if p.name.isdigit())
    newest = snapshots[-1]
    result = {}
    vendor = Path('vendor')
    for p in sorted((vendor/'base').rglob('*.lsrk')):
        matches = [s for s in snapshots if (s/p.name).is_file()
                   and (s/p.name).read_bytes() == p.read_bytes()]
        print(p, 'matches snapshots', [s.name for s in matches], flush=True)
        if newest not in matches:
            raise SystemExit(f'{p} must match snapshot {newest.name}')
        result[str(p)] = newest.name
    if not result:
        raise SystemExit('missing base sources')
    for group, shared in [('libm', root/'base/libm'), ('markdown', root/'markdown')]:
        for p in sorted((vendor/group).glob('*.lsrk')):
            if p.read_bytes() != (shared/p.name).read_bytes():
                raise SystemExit(f'{p} differs from shared {group}')
            result[str(p)] = group
    return result
