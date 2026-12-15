"""Check the exact bytes of direct and nested copies, including libm."""
from pathlib import Path
import re


def module(file, root):
    # Some upstream trees embed the snapshot number in the path.
    relative = file.relative_to(root).as_posix()
    return re.sub(r'^(?:snapshot/)?[0-9]{3}/', '', relative)


def audit_base(src):
    snapshots = src.parents[1] / 'base/snapshot'
    versions = sorted(s for s in snapshots.glob('[0-9][0-9][0-9]') if s.is_dir())
    if not versions:
        raise ValueError(f'no published base snapshots in {snapshots}')
    matches = {}
    failures = []
    for root in sorted(src.rglob('vendor/base')):
        for file in sorted(root.rglob('*.lsrk')):
            relative = file.relative_to(src).as_posix()
            name = module(file, root)
            data = file.read_bytes()
            latest = next((v.name for v in reversed(versions)
                           if (v/name).is_file() and (v/name).read_bytes() == data), None)
            print('base', latest or 'unpublished', relative, flush=True)
            matches[relative] = latest
            if latest is None:
                failures.append(relative)
    if failures or not matches:
        raise ValueError(f'unpublished or missing base copies: {failures}')
    return dict(newest=versions[-1].name, matched=matches)


if __name__ == '__main__':
    audit_base(Path(__file__).resolve().parents[1])
