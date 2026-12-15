"""Refuse local changes to shared base code before joining the K libraries."""
from pathlib import Path

def check():
    snapshots=sorted(p for p in Path('../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    newest=snapshots[-1]
    result={}
    for file in sorted(Path('vendor/base').rglob('*')):
        if not file.is_file():
            continue
        rel=file.relative_to('vendor/base')
        if rel.parts[0].isdigit():
            rel=Path(*rel.parts[1:])
        matches=[p.name for p in snapshots if (p/rel).is_file() and (p/rel).read_bytes()==file.read_bytes()]
        if newest.name not in matches:
            raise SystemExit(f'{file} matches {matches}, expected shared snapshot {newest.name}')
        print(file,'matches snapshot',newest.name)
        result[str(file)]=newest.name
    return result
