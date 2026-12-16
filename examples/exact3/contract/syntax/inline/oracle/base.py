"""Check the shared syntax vendor by content independently of its label."""
from pathlib import Path
syntax = Path(__file__).resolve().parents[2]
snapshots = sorted((syntax.parents[1]/'base/snapshot').glob('[0-9]*'), reverse=True)
for path in sorted((syntax/'vendor/base').rglob('*.lsrk')):
    rel = path.relative_to(syntax/'vendor/base')
    matches = [s.name for s in snapshots if (s/rel).is_file() and (s/rel).read_bytes()==path.read_bytes()]
    if not matches:
        raise SystemExit(f'{rel} differs from every published snapshot')
    print(f'{rel} matches base {matches[0]}')
