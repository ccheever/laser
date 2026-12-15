"""Check direct and transitive base imports against the published copies."""
from pathlib import Path

def verify():
    snapshots=sorted(p for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    assert snapshots
    checked={}
    for p in sorted(Path('vendor').rglob('*.lsrk')):
        if 'base' not in p.parts: continue
        name=Path(*p.parts[p.parts.index('base')+1:])
        if name.parts[0].isdigit(): name=Path(*name.parts[1:])
        raw=p.read_bytes()
        matches=[d.name for d in snapshots if (d/name).is_file() and (d/name).read_bytes()==raw]
        print(p,'matches base',', '.join(matches) or 'NONE',flush=True)
        if snapshots[-1].name not in matches:
            raise SystemExit(f'{p} must match base snapshot {snapshots[-1].name}')
        checked[str(p)]=matches[-1]
    assert checked
    return checked

if __name__=='__main__': verify()
