from pathlib import Path
import shutil, os


def vendor_check():
    # The comparison root is outside kmutate's isolated pages copy.
    owners=Path(os.environ.get('PAGES_OWNERS','../..'))
    bad=[]
    for group in ('location','route','plan'):
        files=sorted((Path('vendor')/group).rglob('*.lsrk'))
        if not files: raise ValueError('missing vendor/'+group)
        for path in files:
            source=owners/path.relative_to('vendor')
            if not source.is_file() or path.read_bytes()!=source.read_bytes():
                bad.append(str(path))
    order=(owners/'location/modules').read_text().splitlines()
    order=order[order.index('entity'):order.index('interface')+1]
    if Path('vendor/location/order').read_text().splitlines()!=order:
        bad.append('vendor/location/order')
    if bad: raise ValueError('vendored source drift: '+', '.join(bad))


def stage_k(work):
    vendor_check()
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
