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
    """Pin the copied sources to their publication, independent of sibling edits."""
    import hashlib,json
    expected=json.loads(Path('oracle/game-source.json').read_text())
    digest=hashlib.sha256()
    seen=set()
    for path in sorted(Path('vendor/game').rglob('*.lsrk')):
        key=path.relative_to('vendor/game').as_posix()
        sha=hashlib.sha256(path.read_bytes())
        if expected['files'].get(key)!=sha.hexdigest():
            raise SystemExit(f"{path} differs from {expected['revision']}")
        digest.update(key.encode()+b'\0'+sha.digest())
        seen.add(key)
    missing=expected['files'].keys()-seen
    if not seen or missing:raise SystemExit(f'Missing game dependencies {sorted(missing)}')
    print(f"Verified {len(seen)} game files against {expected['revision']}",flush=True)
    return dict(files=len(seen),sha256=digest.hexdigest(),revision=expected['revision'])

def inventory():
    """Count the pinned manifest, fixtures and Rust sources once each."""
    import csv
    from collections import Counter
    tree=Path(os.environ['RUST_TREE'])
    files={p.relative_to(tree).as_posix():len(p.read_bytes().splitlines())
           for p in (tree/'game/physics/2d').rglob('*') if p.is_file()}
    with Path('coverage.csv').open() as stream:
        rows=list(csv.DictReader(stream))
    listed={r['rust_path']:int(r['rust_lines']) for r in rows}
    assert len(rows)==len(listed), 'Duplicate coverage path'
    assert files==listed,sorted(files.items()^listed.items())
    for row in rows:
        for k in row['k_paths'].split():
            assert Path(k).is_file(),k
    rust=[p for p in files if p.endswith('.rs')]
    return dict(files=len(files),rust_files=len(rust),rust_lines=sum(files[p] for p in rust),
                other_lines=sum(files.values())-sum(files[p] for p in rust),
                rungs=dict(Counter(r['rung'] for r in rows)),
                statuses=dict(Counter(r['status'] for r in rows)))
