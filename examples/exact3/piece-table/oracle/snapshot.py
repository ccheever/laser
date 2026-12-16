"""Check every vendored K module against the same published version."""
from pathlib import Path

root = Path('vendor')
versions = sorted(p for p in Path('../base/snapshot').iterdir() if p.name.isdigit())
pin = (root / 'base/SNAPSHOT').read_text().strip()
for path in sorted(root.rglob('*.lsrk')):
    name = path.relative_to(root)
    if name.parts[0] == 'base':
        name = name.relative_to('base')
    data = path.read_bytes()
    matches = [p.name for p in versions if (p / name).is_file()
               and (p / name).read_bytes() == data]
    print(path, 'matches snapshots', ', '.join(matches) or 'none')
    if versions[-1].name not in matches:
        raise SystemExit(f'{path} differs from newest snapshot {versions[-1].name} (last adoption {pin})')

# Optional siblings from base/toml/ADOPT.md are published separately.
for path in sorted(Path('shared-toml').glob('*.lsrk')):
    upstream = Path('../base/toml') / path.name
    if upstream.exists() and upstream.read_bytes() != path.read_bytes():
        raise SystemExit(f'{path} differs from {upstream}')
