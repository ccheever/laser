"""Audit the actual assembled K and vendored snapshots on every build."""
from collections import Counter
from pathlib import Path
import hashlib, re

def audit(body):
    root=Path('../../base/snapshot')
    newest=max(p.name for p in root.iterdir() if p.is_dir() and p.name.isdecimal())
    snapshots={}
    for p in sorted(Path('vendor/base').rglob('*.lsrk')):
        rel=p.relative_to('vendor/base')
        ref=Path(*rel.parts[1:])
        choices=sorted(d.name for d in root.iterdir() if (d/ref).is_file() and (d/ref).read_bytes()==p.read_bytes())
        print(p,'snapshots',choices,flush=True)
        if not choices or choices[-1]!=newest or rel.parts[0]!=newest:
            raise ValueError(f'{p} must equal snapshot {newest}')
        snapshots[str(p)]=newest
    for p in Path('vendor').rglob('*.lsrk'):
        if 'base' in p.parts: continue
        ref=Path('../..')/p.relative_to('vendor')
        if not ref.exists() or p.read_bytes()!=ref.read_bytes(): raise ValueError(f'drift: {p}')
    names=Counter(re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)',body))
    duplicates=sorted(n for n,k in names.items() if k>1)
    if duplicates: raise ValueError('duplicates '+repr(duplicates))
    return dict(base=snapshots,declarations=len(names),duplicates=duplicates,
                fields_sha256=hashlib.sha256(Path('vendor/base/006/fields.lsrk').read_bytes()).hexdigest())
