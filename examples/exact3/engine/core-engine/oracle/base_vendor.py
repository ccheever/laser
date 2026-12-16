"""Refuse private forks and inventory every published base dependency."""
from pathlib import Path
import os


def relative(path):
    parts = path.parts
    for i, part in enumerate(parts[:-1]):
        if part == 'vendor' and parts[i+1] == 'base':
            suffix = parts[i+2:]
            if suffix[0] == 'snapshot' and len(suffix) >= 3 and suffix[1].isdigit():
                suffix = suffix[1:]
            return Path(*(suffix[1:] if suffix[0].isdigit() else suffix))
    return None


def audit():
    root = Path(os.environ.get('CE_BASE_SNAPSHOTS', '../../base/snapshot'))
    releases = sorted(d for d in root.iterdir() if d.is_dir() and d.name.isdigit())
    if not releases:
        raise RuntimeError(f'No base snapshots found in {root}')
    versions = {}
    failures = []
    for path in sorted(Path('.').glob('**/vendor/base/**/*.lsrk')):
        name = relative(path)
        data = path.read_bytes()
        same = [d.name for d in releases if (d / name).is_file() and (d / name).read_bytes() == data]
        versions[str(path)] = same
        print('base', path, ','.join(same) or 'UNPUBLISHED', flush=True)
        if not same:
            failures.append(str(path))
    if failures or not versions:
        raise RuntimeError(f'Unpublished base sources or no sources checked: {failures}')
    return dict(newest=releases[-1].name, versions=versions)


if __name__ == '__main__':
    audit()
