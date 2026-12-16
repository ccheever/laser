from pathlib import Path
import shutil, os


def stage_k(work):
    # kmutate copies only pages, so pass the original snapshot root explicitly.
    root=Path(os.environ.get('PAGES_SNAPSHOTS','../../base/snapshot'))
    newest=max(p for p in root.iterdir() if p.name.isdigit() and p.is_dir())
    paths=sorted(Path('vendor/base').rglob('*.lsrk'))
    assert paths
    for path in paths:
        if path.read_bytes()!=(newest/path.name).read_bytes():
            raise ValueError(f'{path} differs from snapshot {newest.name}')
        print(path.name,'matches',newest.name)
        shutil.copyfile(path,work/path.name)
    shared=Path(os.environ.get('PAGES_SHARED','../types.lsrk'))
    shutil.copyfile(shared,work/'types.lsrk')
    shutil.copyfile(shared.parent/'shared/file_map.lsrk',work/'file_map.lsrk')
    sources=[Path(name) for name in Path('order').read_text().splitlines()]
    assert set(Path('.').glob('*.lsrk'))=={p for p in sources if p.parent==Path('.')}
    lines=[line for p in sources for line in p.read_text().splitlines()]
    return '\n'.join([s for s in lines if s.startswith('from ')]+[s for s in lines if not s.startswith('from ')])+'\n'
