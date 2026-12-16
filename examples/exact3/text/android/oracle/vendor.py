import hashlib
from pathlib import Path

def verify():
    base=Path('../../base/snapshot')
    latest=max(p for p in base.iterdir() if p.is_dir() and p.name.isdigit())
    roots={'layout':Path('../../layout/api'),'base':latest,'tables':Path('../tables')}
    vendor={}
    for path in sorted(Path('vendor').glob('*/*.lsrk')):
        folder=path.parent.name
        src=roots[folder]
        if folder=='layout' and path.name!='shared.lsrk': src/='text'
        assert (src/path.name).read_bytes()==path.read_bytes(),path
        vendor[str(path)]=hashlib.sha256(path.read_bytes()).hexdigest()
    print('Verified base snapshot',latest.name,'and vendored layout and Unicode sources')
    return dict(snapshot=latest.name,files=vendor)
