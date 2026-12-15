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
        files[str(rel)]=matches[0]
        print(f'{f} matches base {matches[0]}',flush=True)
    return files

if __name__=='__main__':snapshots()
