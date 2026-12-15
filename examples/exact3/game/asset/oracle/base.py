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

# Copies of other lanes' files: report drift since the copy was taken.
sources = {
    'vendor/game/core/chance.lsrk': '../core/base/chance.lsrk',
    'vendor/game/core/registry.lsrk': '../core/schema/registry.lsrk',
    'vendor/game/core/types.lsrk': '../core/types.lsrk',
    'vendor/gpu/device/schema.lsrk': '../../gpu/device/schema.lsrk',
}
for path in sorted(Path('vendor/game').rglob('*.lsrk')) + sorted(Path('vendor/gpu').rglob('*.lsrk')):
    if str(path) in sources:
        tree = Path(sources[str(path)])
    elif path.parts[1] == 'gpu':
        tree = Path('../..') / path.relative_to('vendor')
    else:
        tree = Path('..') / path.relative_to('vendor/game')
    same = tree.is_file() and tree.read_bytes() == path.read_bytes()
    print(path, 'equals' if same else 'differs from', tree)
