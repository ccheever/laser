"""Require the bytes of the latest published base snapshot, regardless of its label."""
from pathlib import Path
cli=Path(__file__).resolve().parents[2]
snapshots=sorted(p for p in (cli/'../../base/snapshot').iterdir() if p.name.isdigit())
local=cli/'vendor/base'
paths=sorted(local.rglob('*.lsrk'))
if not paths or not snapshots: raise SystemExit('missing base or snapshot')
failed=[]
for path in paths:
    name=path.relative_to(local)
    matches=[p.name for p in snapshots if (p/name).is_file() and (p/name).read_bytes()==path.read_bytes()]
    print('vendor/base/'+str(name),'matches',','.join(matches) or 'none')
    if snapshots[-1].name not in matches:failed.append(str(name))
if failed:raise SystemExit('stale base files '+str(failed))
