from pathlib import Path
import shutil, os


def stage_k(work):
    snapshot=Path('../../base/snapshot')
    for path in sorted(Path('vendor/base').glob('*/*.lsrk')):
        if snapshot.is_dir():
            newest=max(p.name for p in snapshot.iterdir() if p.name.isdigit())
            assert path.read_bytes()==(snapshot/newest/path.name).read_bytes(),path
            print(path.name,'matches',newest)
        shutil.copyfile(path,work/path.name)
    shared=Path('../types.lsrk')
    if not shared.exists():
        shared=Path(os.environ['PAGES_SHARED'])
    shutil.copyfile(shared,work/shared.name)
    lines = [line for p in sorted(Path('.').glob('*.lsrk')) for line in p.read_text().splitlines()]
    return '\n'.join([s for s in lines if s.startswith('from ')]+[s for s in lines if not s.startswith('from ')])+'\n'
