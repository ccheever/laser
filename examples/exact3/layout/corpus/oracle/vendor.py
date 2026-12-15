"""Refuse private base changes and report byte-identical published versions."""
from pathlib import Path

def check_base():
    root=Path(__file__).resolve().parents[1]
    versions=sorted(p for p in (root/'../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    if not versions: raise RuntimeError('no base snapshots in checkout')
    result={}
    for directory in sorted(root.glob('**/vendor/base')):
        for source in sorted(directory.rglob('*.lsrk')):
            relative=source.relative_to(directory)
            matches=[p.name for p in versions if (p/relative).is_file()
                     and (p/relative).read_bytes()==source.read_bytes()]
            name=str(source.relative_to(root))
            print(name,'matches base',','.join(matches) or 'NONE',flush=True)
            if versions[-1].name not in matches:
                raise RuntimeError(f'{name} must match base {versions[-1].name}')
            result[name]=matches
    if not result: raise RuntimeError('no vendored base files')
    return result

if __name__=='__main__':
    check_base()
