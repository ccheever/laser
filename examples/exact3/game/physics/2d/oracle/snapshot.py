"""Verify copied base sources, including the libm license, byte for byte."""
import os
from pathlib import Path

def snapshots():
    root=Path(os.environ.get('P2_SNAPSHOTS','../../../base/snapshot'))
    published=sorted((p for p in root.iterdir() if p.name.isdecimal() and p.is_dir()),reverse=True)
    files={}
    for f in sorted(Path('vendor/base').rglob('*')):
        if not f.is_file():continue
        rel=f.relative_to('vendor/base')
        matches=[d.name for d in published if (d/rel).is_file() and f.read_bytes()==(d/rel).read_bytes()]
        if not matches:raise SystemExit(f'{f} differs from every published base snapshot')
        if matches[0]!=published[0].name:
            raise SystemExit(f'{f} matches base {matches[0]}, latest is {published[0].name}')
        files[str(rel)]=matches[0]
        print(f'{f} matches base {matches[0]}',flush=True)
    return files

if __name__=='__main__':snapshots()

def game_snapshot():
    """Reject both stale and locally edited dependency declarations."""
    import hashlib
    game=Path(os.environ.get('P2_GAME','../..'))
    digest=hashlib.sha256()
    count=0
    for path in sorted(Path('vendor/game').rglob('*.lsrk')):
        key=path.relative_to('vendor/game')
        data=path.read_bytes()
        if not (game/key).is_file() or data!=(game/key).read_bytes():
            raise SystemExit(f'{path} differs from game/{key}')
        digest.update(key.as_posix().encode()+b'\0'+hashlib.sha256(data).digest())
        count+=1
    if not count:raise SystemExit('Missing game dependencies')
    print(f'Verified {count} game files against the checkout',flush=True)
    return dict(files=count,sha256=digest.hexdigest())
