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
    # Every other vendored file is a byte copy of the shared port it names.
    for group, shared in [('libm', root/'base/libm'), ('markdown', root/'markdown'),
                          ('plan', root/'plan'), ('seam', root/'data/seam')]:
        for p in sorted((vendor/group).rglob('*.lsrk')):
            q = shared/p.relative_to(vendor/group)
            if not q.is_file() or p.read_bytes() != q.read_bytes():
                raise SystemExit(f'{p} differs from shared {q}')
            result[str(p)] = group
    unknown = [p for p in vendor.iterdir() if p.name not in ('base', 'libm', 'markdown', 'plan', 'seam')]
    if unknown:
        raise SystemExit(f'unverified vendored directories {unknown}')
    return result
