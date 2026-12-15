"""Check vendored base modules against all published snapshots."""
from pathlib import Path

root = Path(__file__).resolve().parents[1]
published = sorted(d for d in (root/'../../base/snapshot').iterdir() if d.name.isdigit())
local = root/'vendor/base'
declared = (local/'SNAPSHOT').read_text().strip()
latest = published[-1].name
failures = []
for module in sorted(local.rglob('*.lsrk')):
    name = module.relative_to(local).as_posix()
    data = module.read_bytes()
    matches = [d.name for d in published if (d/name).is_file()
               and data==(d/name).read_bytes()]
    print('vendor/base/'+name, 'matches', ','.join(matches) or 'none')
    if latest not in matches:
        failures.append(name)
if failures or declared!=latest or not list(local.rglob('*.lsrk')):
    raise SystemExit(f'base snapshot {declared}, expected {latest}, mismatches {failures}')
