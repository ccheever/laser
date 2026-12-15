"""Compare all shared sources against the repository's published snapshots."""
from pathlib import Path

snapshots = sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
if not snapshots:
    raise SystemExit("Missing examples/exact3/base/snapshot")
for path in sorted(Path('vendor/base').rglob('*.lsrk')):
    matches = [s.name for s in snapshots if (s/path.name).is_file()
               and (s/path.name).read_bytes() == path.read_bytes()]
    print(path, 'matches', *matches)
    if snapshots[-1].name not in matches:
        raise SystemExit(f'{path} differs from {snapshots[-1]}')
