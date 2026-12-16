"""Resolve the newest snapshot by content, including the shared text provider."""
from pathlib import Path

snapshots = Path('../../../base/snapshot')
latest = max(p for p in snapshots.iterdir() if p.name.isdigit() and p.is_dir())
for file in [Path('../vendor/base/text.lsrk'), *sorted(Path('vendor/base').glob('*.lsrk'))]:
    assert file.read_bytes() == (latest/file.name).read_bytes(), file
    print(file, 'matches snapshot', latest.name)
