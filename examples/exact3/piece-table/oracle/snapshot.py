"""Compare vendored base modules with published immutable snapshots."""
from pathlib import Path

vendor = Path('vendor/base')
versions = sorted(p for p in Path('../base/snapshot').iterdir() if p.name.isdigit())
pin = (vendor / 'SNAPSHOT').read_text().strip()
for path in sorted(vendor.glob('*.lsrk')):
    data = path.read_bytes()
    matches = [p.name for p in versions if (p / path.name).is_file()
               and (p / path.name).read_bytes() == data]
    print(path, 'matches snapshots', ', '.join(matches) or 'none')
    if pin not in matches:
        raise SystemExit(f'{path} differs from snapshot {pin}')
